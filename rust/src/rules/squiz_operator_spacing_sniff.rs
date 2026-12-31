use std::collections::HashMap;
use std::path::Path;

use crate::calls::space;
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, line_breaks};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_operators::operators;
use crate::phpcs_report::{CodingError, Report, text};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space around operators, instead of line breaks too unless
/// ignore_newlines is set.
#[derive(Clone, Copy)]
pub struct SquizOperatorSpacingSniff {
    pub ignore_newlines: bool,
    pub ignore_spacing_before_assignments: bool,
}

impl Default for SquizOperatorSpacingSniff {
    fn default() -> Self {
        SquizOperatorSpacingSniff {
            ignore_newlines: false,
            ignore_spacing_before_assignments: true,
        }
    }
}

impl Fixer for SquizOperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/OperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("ignoreNewlines").and_then(Value::as_bool) {
            f.ignore_newlines = v;
        }
        let before_assignments = options.get("ignoreSpacingBeforeAssignments");
        if let Some(v) = before_assignments.and_then(Value::as_bool) {
            f.ignore_spacing_before_assignments = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in operators(s, false).into_iter().rev() {
            changed |= self.fix_after(s, i);
            changed |= i > 0 && self.fix_before(s, i);
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let s = Stream::from_source(&f.src);
        let found = operators(&s, false);
        // where they start, and if they assign
        let mut operators = HashMap::new();
        let mut start = 0;
        for i in 0..s.len() {
            if found.binary_search(&i).is_ok() {
                operators.insert(start, is_assignment(s.at(i)));
            }
            start += s.at(i).value.len();
        }
        let is_comment = |i: &usize| f.is_empty(*i) && !f.is_space(*i);
        for i in 0..f.len() {
            let Some(is_assignment) = operators.get(&f.start(i)) else {
                continue;
            };
            if f.is(i, b"&") {
                continue;
            }
            let name = text(f, i);
            let is_assignment = *is_assignment || f.is(i, b"=>");
            let prev = f.prev_non_space(i).filter(is_comment);
            if (!is_assignment || !self.ignore_spacing_before_assignments)
                && f.is_space(i - 1)
                && let Some(prev) = prev
            {
                let found = if f.line(prev) != f.line(i) {
                    "newline".to_string()
                } else {
                    f.length(i - 1).to_string()
                };
                if found != "1" && !(found == "newline" && self.ignore_newlines) {
                    let message = format!("Expected 1 space before \"{name}\"; {found} found");
                    report.add(i, "SpacingBefore", message);
                }
            }
            let next = f.next_non_space(i + 1).filter(is_comment);
            if next.is_some()
                && !self.ignore_newlines
                && f.is_space(i + 1)
                && f.line(i + 2) != f.line(i)
            {
                let message = format!("Expected 1 space after \"{name}\"; newline found");
                report.add(i, "SpacingAfter", message);
            }
        }
        report.into_errors()
    }
}

fn set_space(s: &mut Stream, i: usize, v: &[u8]) -> bool {
    let is_new = s.at(i).value != v;
    if is_new {
        s.set_value(i, v);
    }
    is_new
}

impl SquizOperatorSpacingSniff {
    /// The single space the sniff wants, or a line break it is told to ignore.
    fn is_spacing_ok(&self, s: &Stream, i: usize, newline: bool) -> bool {
        if newline {
            self.ignore_newlines
        } else {
            s.phpcs_width(i) == 1
        }
    }

    fn fix_after(&self, s: &mut Stream, i: usize) -> bool {
        let next = i + 1;
        if next >= s.len() {
            return false;
        }
        if s.kind(next) != Kind::Whitespace {
            if s.is_punct(Some(i), b"?") && s.is_punct(Some(next), b":") {
                return false;
            }
            s.insert_at(next, space());
            return true;
        }
        let keeps_comment_line = next + 1 < s.len()
            && s.at(next).has_newline()
            && s.at(next + 1).is_comment()
            && !s.is_punct(Some(i), b"&");
        let newline = s.at(next).has_newline();
        if next + 1 >= s.len() || self.is_spacing_ok(s, next, newline) || keeps_comment_line {
            return false;
        }
        set_space(s, next, b" ")
    }

    fn fix_before(&self, s: &mut Stream, i: usize) -> bool {
        let before = i - 1;
        if !s.is_phpcs_space(before) {
            if s.is_punct(Some(i), b":") && s.is_punct(Some(before), b"?") {
                return false;
            }
            s.insert_at(i, space());
            return true;
        }
        let comment_end = s.comment_newline(before);
        let newline = comment_end > 0 || s.at(before).has_newline();
        let is_ok = self.is_spacing_ok(s, before, newline);
        // what aligns assignments stays
        let aligned = is_assignment(s.at(i)) || s.is_punct(Some(i), b"=>");
        if !s.is_punct(Some(i), b"&") && aligned && self.ignore_spacing_before_assignments {
            return false;
        }
        if is_ok {
            return false;
        }
        if s.is_punct(Some(i), b"&") {
            let v = &s.at(before).value;
            let kept = comment_end + before_last_line(&v[comment_end..]).len();
            let fixed = [&v[..kept], b" "].concat();
            return set_space(s, before, &fixed);
        }
        if before > 0 && s.at(before - 1).is_comment() {
            return false;
        }
        set_space(s, before, b" ")
    }
}

/// v without its last line, which can be one that ends with a line break.
fn before_last_line(v: &[u8]) -> &[u8] {
    let tail = after_last_break(v);
    if !tail.is_empty() || line_breaks(v) == 0 {
        return &v[..v.len() - tail.len()];
    }
    let rest = v.strip_suffix(b"\n").unwrap_or(v);
    let rest = rest.strip_suffix(b"\r").unwrap_or(rest);
    &rest[..rest.len() - after_last_break(rest).len()]
}
