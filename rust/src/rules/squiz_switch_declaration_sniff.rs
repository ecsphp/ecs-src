use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;

/// Indents each "case" and its "break" one level deeper than the "switch", on
/// lines of their own, with a blank line after the "break".
#[derive(Clone, Copy)]
pub struct SquizSwitchDeclarationSniff {
    pub indent: usize,
}

impl Default for SquizSwitchDeclarationSniff {
    fn default() -> Self {
        Self { indent: INDENT }
    }
}

impl Fixer for SquizSwitchDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\SwitchDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/SwitchDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(
            s,
            |f, i| f.scopes().codes[i] == "switch",
            |f, i| lay_out(f, i, self.indent),
        )
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.scopes().codes[i] == "switch") {
            report_switch(f, i, &mut report);
        }
        report.into_errors()
    }
}

fn lay_out(f: &PhpcsFixer, switch: usize, level: usize) {
    let scopes = f.scopes();
    let Some(end) = scopes.scopes[switch].closer else {
        return;
    };
    let indent = f.column(switch) - 1 + level;
    let mut next = next_case(f, switch + 1, end);
    while let Some(case) = next {
        next = next_case(f, case + 1, end);
        let lower = f.content(case).to_ascii_lowercase();
        if f.content(case) != lower {
            f.replace(case, lower);
        }
        if scopes.codes[case] == "case" && f.content(case + 1) != b" " {
            if f.is_space(case + 1) {
                f.replace(case + 1, b" ");
            } else {
                f.append(case, b" ");
            }
        }
        start_line(f, case, indent);
        let Some(open) = scopes.scopes[case].opener else {
            continue;
        };
        if scopes.codes[open] == "close_tag" {
            f.append(f.prev_non_space(open).unwrap_or(0), b":");
        }
        if f.is_space(open - 1) {
            f.clear(open - 1);
        }
        if let Some(close) = scopes.scopes[case].closer
            && is_breaking(scopes.codes[close])
            && scopes.scopes[close].condition == Some(case)
        {
            lay_out_body(f, case, (open, close), end, (indent, level));
        }
    }
}

/// The next "case" or "default" that is not in a switch of its own.
pub(super) fn next_case(f: &PhpcsFile, start: usize, end: usize) -> Option<usize> {
    let mut i = start;
    while i < end {
        match f.scopes().codes[i] {
            "switch" => i = f.scopes().scopes[i].closer?,
            "case" | "default" => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Puts the token on a line of its own, with the indent.
fn start_line(f: &PhpcsFixer, i: usize, indent: usize) {
    let prev = f.prev_non_space(i).unwrap_or(0);
    if f.line(prev) == f.line(i) {
        let line = [f.eol, &spaces(indent)].concat();
        if f.is_space(prev + 1) {
            f.replace(prev + 1, line);
        } else {
            f.append(prev, &line);
        }
    } else if f.column(i) != indent + 1 {
        if f.column(i) == 1 || !f.is_space(i - 1) {
            f.prepend(i, &spaces(indent));
        } else {
            f.replace(i - 1, spaces(indent));
        }
    }
}

fn report_switch(f: &PhpcsFile, switch: usize, report: &mut Report) {
    let scopes = f.scopes();
    let Some(end) = scopes.scopes[switch].closer else {
        return;
    };
    let (mut has_case, mut has_default) = (false, false);
    let mut next = next_case(f, switch + 1, end);
    while let Some(case) = next {
        next = next_case(f, case + 1, end);
        let is_case = scopes.codes[case] == "case";
        has_case |= is_case;
        has_default |= !is_case;
        let (Some(open), Some(close)) = (scopes.scopes[case].opener, scopes.scopes[case].closer)
        else {
            continue;
        };
        if !is_breaking(scopes.codes[close]) {
            if !is_case {
                let message = "DEFAULT case must have a breaking statement";
                report.add(case, "DefaultNoBreak", message);
            }
            continue;
        }
        if scopes.scopes[close].condition == Some(case) {
            report_blank_lines(f, case, (open, close), end, report);
        }
        if scopes.codes[close] != "break" {
            continue;
        }
        if is_case && !has_content(f, open, close) {
            report.add(case, "EmptyCase", "Empty CASE statements are not allowed");
        } else if !is_case && (open + 1..close).all(|i| f.is_space(i)) {
            let message = "Comment required for empty DEFAULT case";
            report.add(case, "EmptyDefault", message);
        }
    }
    if !has_default {
        let message = "All SWITCH statements must contain a DEFAULT case";
        report.add(switch, "MissingDefault", message);
    }
    if f.column(end) != f.column(switch) {
        let message = "Closing brace of SWITCH statement must be aligned with SWITCH keyword";
        report.add(end, "CloseBraceAlign", message);
    }
    if !has_case {
        let message = "SWITCH statements must contain at least one CASE statement";
        report.add(switch, "MissingCase", message);
    }
}

fn is_breaking(code: &str) -> bool {
    matches!(
        code,
        "break" | "return" | "continue" | "throw" | "exit" | "goto"
    )
}

/// Something other than comments and further cases is between the tokens.
fn has_content(f: &PhpcsFile, open: usize, close: usize) -> bool {
    let mut i = open + 1;
    while i < close {
        if f.scopes().codes[i] == "case" {
            i = f.scopes().scopes[i].opener.unwrap_or(i);
        } else if !f.is_empty(i) {
            return true;
        }
        i += 1;
    }
    false
}

fn report_blank_lines(
    f: &PhpcsFile,
    case: usize,
    (open, close): (usize, usize),
    switch_end: usize,
    report: &mut Report,
) {
    let name = f.scopes().codes[case];
    if f.line(close) - f.line(f.prev_non_space(close).unwrap_or(close)) > 1 {
        let message = "Blank lines are not allowed before case breaking statements";
        report.add(close, "SpacingBeforeBreak", message);
    }
    let end = f.scopes().end_of_statement(f, close);
    let next = next_relevant(f, end, close, switch_end);
    if name == "default" && f.line(next) > f.line(end) + 1 {
        let message = "Blank lines are not allowed after the DEFAULT case's breaking statement";
        report.add(close, "SpacingAfterDefaultBreak", message);
    }
    if f.line(next_relevant(f, open, open, close)) > f.line(case) + 1 {
        let (code, name) = if name == "default" {
            ("SpacingAfterDefault", "DEFAULT")
        } else {
            ("SpacingAfterCase", "CASE")
        };
        let message = format!("Blank lines are not allowed after {name} statements");
        report.add(case, code, message);
    }
}

/// The first token behind start that is code, or a comment on another line than
/// the token at i.
fn next_relevant(f: &PhpcsFile, start: usize, i: usize, end: usize) -> usize {
    let is_relevant = |j: &usize| !f.is_empty(*j) || (!f.is_space(*j) && f.line(*j) != f.line(i));
    (start + 1..end).find(is_relevant).unwrap_or(end)
}

fn lay_out_body(
    f: &PhpcsFixer,
    case: usize,
    (open, close): (usize, usize),
    switch_end: usize,
    (indent, level): (usize, usize),
) {
    start_line(f, close, indent);

    let end = f.scopes().end_of_statement(f, close);
    let next = next_relevant(f, end, close, switch_end);
    if next < switch_end && f.scopes().codes[case] == "case" && f.line(next) != f.line(end) + 2 {
        f.changeset(|| one_blank_line(f, end, next, indent));
    }

    let first = next_relevant(f, open, open, close);
    if f.line(first) == f.line(case) {
        let line = [f.eol, &spaces(indent + level)].concat();
        if f.is_space(first - 1) {
            f.replace(first - 1, line);
        } else {
            f.prepend(first, &line);
        }
    }
}

fn one_blank_line(f: &PhpcsFixer, end: usize, next: usize, indent: usize) {
    if f.line(next) == f.line(end) {
        let line = [f.eol, f.eol, &spaces(indent)].concat();
        if f.is_space(next - 1) {
            f.replace(next - 1, line);
        } else {
            f.prepend(next, &line);
        }
        return;
    }
    for i in end + 1..next {
        if f.line(i) == f.line(end) {
            if f.line(i + 1) != f.line(i) {
                f.append(i, f.eol);
            }
        } else if f.line(i) == f.line(next) {
            break;
        } else {
            f.clear(i);
        }
    }
}
