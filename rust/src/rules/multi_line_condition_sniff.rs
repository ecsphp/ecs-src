use std::path::Path;

use super::psr2_control_structure_spacing_sniff::condition;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_functions::INDENT;
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

/// Lays out the condition of an "if": no space after the "(", each further line
/// indented and started by its operator, the ")" on a line of its own.
#[derive(Clone, Copy)]
pub struct MultiLineConditionSniff {
    pub indent: usize,
}

impl Default for MultiLineConditionSniff {
    fn default() -> Self {
        Self { indent: INDENT }
    }
}

impl Fixer for MultiLineConditionSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\MultiLineConditionSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/ControlStructures/MultiLineConditionSniff.php"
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
        fix_file(s, |f| {
            for i in 0..f.len() {
                if f.is_any_keyword(i, &[b"if", b"elseif"])
                    && let Some((open, close)) = condition(f, i)
                {
                    lay_out(f, i, open, close, self.indent);
                }
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is_any_keyword(i, &[b"if", b"elseif"])) {
            if let Some((open, close)) = condition(f, i) {
                report_operators(f, open, close, &mut report);
            }
        }
        report.into_errors()
    }
}

fn lay_out(f: &PhpcsFixer, keyword: usize, open: usize, close: usize, indent: usize) {
    if f.is_space(open + 1) {
        f.clear(open + 1);
    }
    let start = f.first_on_line(keyword);
    let base = if f.is_space(start) {
        f.length(start)
    } else {
        0
    };
    let mut line = f.line(open);
    let mut i = open + 1;
    while i <= close {
        if i == close && f.line(open) != f.line(close) {
            break_before(f, close);
        }
        if f.line(i) != line {
            line = f.line(i);
            let is_closer = f.line(i) == f.line(close) && f.next_non_space(i) == Some(close);
            if f.kind(i) == Kind::Comment {
                i += 1;
                continue;
            }
            indent_line(f, i, if is_closer { base } else { base + indent });
            start_with_operator(f, open, i, close);
        }
        if f.kind(i) == Kind::Ident
            && let Some(paren) = f.next_non_space(i + 1).filter(|&j| f.is(j, b"("))
            && let Some(end) = f.closer(paren)
        {
            i = end;
            line = f.line(i);
        }
        i += 1;
    }
    space_before_body(f, close);
}

/// Reports lines without an operator that a comment keeps from being joined.
fn report_operators(f: &PhpcsFile, open: usize, close: usize, report: &mut Report) {
    let mut line = f.line(open);
    let mut i = open + 1;
    while i <= close {
        let starts_line = f.line(i) != line;
        line = f.line(i);
        if starts_line && f.kind(i) == Kind::Comment {
            i += 1;
            continue;
        }
        if starts_line
            && let Some(next) = f.next_effective(i)
            && next != close
            && f.line(next) == line
        {
            let prev = f.prev_effective(i).unwrap_or(open).max(open);
            if !is_operator(f, next)
                && !is_operator(f, prev)
                && (prev + 1..next).any(|j| !f.is_space(j))
            {
                let message =
                    "Each line in a multi-line IF statement must begin with a boolean operator";
                report.add(next, "StartWithBoolean", message);
            }
        }
        if f.kind(i) == Kind::Ident
            && let Some(paren) = f.next_non_space(i + 1).filter(|&j| f.is(j, b"("))
            && let Some(end) = f.closer(paren)
        {
            i = end;
            line = f.line(i);
        }
        i += 1;
    }
}

fn break_before(f: &PhpcsFixer, close: usize) {
    let prev = f.prev_non_space(close).unwrap_or(0);
    if f.line(prev) != f.line(close) {
        return;
    }
    let comment = f.next_non_space(close + 1);
    let comment = comment.filter(|&next| f.kind(next) == Kind::Comment);
    match comment.map(|comment| f.next_effective(comment + 1)) {
        None => f.prepend(close, f.eol),
        Some(Some(next)) => f.changeset(|| {
            f.clear(close);
            f.prepend(next, b")");
        }),
        Some(None) => {}
    }
}

fn indent_line(f: &PhpcsFixer, i: usize, expected: usize) {
    let found = if f.is_space(i) { f.length(i) } else { 0 };
    if found == expected {
        return;
    }
    if found == 0 {
        f.prepend(i, &spaces(expected));
    } else {
        f.replace(i, spaces(expected));
    }
}

/// Moves the operator at the end of the line before to the one that starts at i.
fn start_with_operator(f: &PhpcsFixer, open: usize, i: usize, close: usize) {
    let Some(next) = f.next_effective(i) else {
        return;
    };
    if next == close || f.line(next) != f.line(i) || is_operator(f, next) {
        return;
    }
    let prev = f.prev_effective(i).unwrap_or(open).max(open);
    if is_operator(f, prev) {
        f.changeset(|| {
            f.clear(prev);
            f.prepend(next, &[f.content(prev), b" "].concat());
        });
    } else if (prev + 1..next).all(|j| f.is_space(j)) {
        (prev + 1..next).for_each(|j| f.clear(j));
    }
}

fn is_operator(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"&&", b"||"]) || f.is_any_keyword(i, &[b"and", b"or", b"xor"])
}

fn space_before_body(f: &PhpcsFixer, close: usize) {
    let body = f.next_non_space(close + 1);
    let Some(body) = body.filter(|&body| f.is_any(body, &[b"{", b":"])) else {
        return;
    };
    if body == close + 1 {
        f.append(close, b" ");
    } else if f.line(body) > f.line(close) || f.length(close + 1) != 1 {
        f.replace(close + 1, b" ");
    }
}
