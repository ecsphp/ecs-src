use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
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
        Self {
            indent: INDENT,
        }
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
            && matches!(
                scopes.codes[close],
                "break" | "return" | "continue" | "throw" | "exit" | "goto"
            )
            && scopes.scopes[close].condition == Some(case)
        {
            lay_out_body(f, case, (open, close), end, (indent, level));
        }
    }
}

/// The next "case" or "default" that is not in a switch of its own.
fn next_case(f: &PhpcsFile, start: usize, end: usize) -> Option<usize> {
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

fn lay_out_body(
    f: &PhpcsFixer,
    case: usize,
    (open, close): (usize, usize),
    switch_end: usize,
    (indent, level): (usize, usize),
) {
    start_line(f, close, indent);

    let end = f.scopes().end_of_statement(f, close);
    let is_relevant = |i: usize| !f.is_empty(i) || (!f.is_space(i) && f.line(i) != f.line(close));
    let next = (end + 1..switch_end).find(|&i| is_relevant(i));
    if let Some(next) = next
        && f.scopes().codes[case] == "case"
        && f.line(next) != f.line(end) + 2
    {
        f.changeset(|| one_blank_line(f, end, next, indent));
    }

    let is_body = |i: usize| !f.is_empty(i) || (!f.is_space(i) && f.line(i) != f.line(open));
    let first = (open + 1..close).find(|&i| is_body(i)).unwrap_or(close);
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
