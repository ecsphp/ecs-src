use std::path::Path;

use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, find};
use crate::phpcs_scope::is_inline_then;
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::Kind;

/// One space around the "?" and ":" of a ternary on one line, none in "?:".
pub struct InlineIfDeclaration;

impl Fixer for InlineIfDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\InlineIfDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/InlineIfDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        find(self.name(), f, path, report_errors)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let pairs = ternaries(s);
        if pairs.is_empty() {
            return false;
        }
        let mut colons: Vec<usize> = pairs.iter().map(|&(_, colon)| colon).collect();
        colons.sort_unstable();
        // the space after each token, None for no space
        let mut edits: Vec<(usize, Option<Vec<u8>>)> = Vec::new();
        for &(question, _) in &pairs {
            let Some(&colon) = colons.iter().find(|&&colon| colon > question) else {
                continue;
            };
            if !is_on_one_line(s, question, colon) {
                continue;
            }
            if s.next_non_whitespace(question) == Some(colon) {
                if colon > question + 1 {
                    edits.push((question, None));
                }
            } else {
                // an inner "?:" can come first
                if !s.is_punct(s.prev_non_whitespace(colon), b"?") {
                    edits.extend(space_before(s, colon));
                }
                edits.extend(space_after(s, question));
            }
            edits.extend(space_after(s, colon));
            edits.extend(space_before(s, question));
        }
        edits.sort_by_key(|&(left, _)| std::cmp::Reverse(left));
        edits.dedup_by_key(|&mut (left, _)| left);
        for (left, space) in &edits {
            match space {
                Some(space) => {
                    set_space_after(s, *left, space);
                }
                None => s.remove_at(left + 1),
            }
        }
        if !edits.is_empty() {
            relex(s);
        }
        !edits.is_empty()
    }
}

/// The ternary and the code after it, up to the next ";" or "," or the end of
/// the parentheses, are on the line of the "?".
fn is_on_one_line(s: &Stream, question: usize, colon: usize) -> bool {
    let mut depth = 0;
    let close = (0..question)
        .rev()
        .find(|&j| {
            depth += i32::from(s.is_punct(Some(j), b")")) - i32::from(s.is_punct(Some(j), b"("));
            depth < 0
        })
        .and_then(|open| s.match_forward(open));
    let end = (colon + 1..close.unwrap_or(s.len()))
        .find(|&j| s.is_any_punct(Some(j), &[b";", b","]))
        .or_else(|| s.prev_non_whitespace(close?));
    end.is_some_and(|end| end > colon && breaks_between(s, question, end) == 0)
}

fn space_after(s: &Stream, i: usize) -> Option<(usize, Option<Vec<u8>>)> {
    let is_one_wide = s.kind(i + 1) == Kind::Whitespace && s.phpcs_width(i + 1) == 1;
    (!is_one_wide).then(|| (i, Some(b" ".to_vec())))
}

/// Across lines only the space in the line of the token at i changes.
fn space_before(s: &Stream, i: usize) -> Option<(usize, Option<Vec<u8>>)> {
    if s.kind(i - 1) != Kind::Whitespace {
        return Some((i - 1, Some(b" ".to_vec())));
    }
    let v = &s.at(i - 1).value;
    if !s.at(i - 1).has_newline() {
        return (s.phpcs_width(i - 1) != 1).then(|| (i - 2, Some(b" ".to_vec())));
    }
    let mut start = v.iter().rposition(|&c| matches!(c, b'\n' | b'\r'))? + 1;
    if start == v.len() && !s.at(i - 2).is_line_comment() {
        // PHP_CodeSniffer takes the last, empty line for the space to replace
        let rest = v.strip_suffix(b"\n").unwrap_or(v);
        let rest = rest.strip_suffix(b"\r").unwrap_or(rest);
        start = rest
            .iter()
            .rposition(|&c| matches!(c, b'\n' | b'\r'))
            .map_or(0, |at| at + 1);
    }
    let space = [&v[..start], b" "].concat();
    (space != *v).then(|| (i - 2, Some(space)))
}

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    let scopes = f.scopes();
    for i in (0..f.len()).filter(|&i| is_inline_then(f, i)) {
        let close = scopes.paren(i).and_then(|open| f.closer(open));
        let colon = f.next(i + 1, |j| scopes.codes[j] == "inline_else");
        let end = (colon.unwrap_or(0) + 1..close.unwrap_or(f.len()))
            .find(|&j| f.is_any(j, &[b";", b","]))
            .or_else(|| f.prev_non_space(close?))
            .unwrap_or(0);
        if f.line(end) != f.line(i) {
            let message = "Inline shorthand IF statement must be declared on a single line";
            report.add(i, "NotSingleLine", message);
        } else if !f.is(f.prev_non_space(i), b")") {
            let message = "Inline shorthand IF statement requires brackets around comparison";
            report.add(i, "NoBrackets", message);
        }
    }
}
