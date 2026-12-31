use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, find};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Moves a "//" comment after a statement to the next line.
pub struct PostStatementCommentSniff;

impl Fixer for PostStatementCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\PostStatementCommentSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/PostStatementCommentSniff.php"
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
        let comments: Vec<usize> = (1..s.len())
            .filter(|&i| follows_statement(s, i) && !in_condition(s, i))
            .collect();
        if comments.is_empty() {
            return false;
        }
        let eol = line_end(s);
        for &i in comments.iter().rev() {
            if s.kind(i - 1) == Kind::Whitespace {
                let v = [s.at(i - 1).value.as_slice(), eol].concat();
                s.set_value(i - 1, v);
            } else {
                s.insert_at(i, Token::new(Kind::Whitespace, eol));
            }
        }
        true
    }
}

fn follows_statement(s: &Stream, i: usize) -> bool {
    let v = &s.at(i).value;
    if s.kind(i) != Kind::Comment || !v.starts_with(b"//") {
        return false;
    }
    let Some(last) = s.prev_non_whitespace(i) else {
        return false;
    };
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let closes = |i: usize| s.at(i).value == b"}";
    let is_same_line = !s.tokens()[last + 1..i]
        .iter()
        .any(|t| t.value.iter().any(is_break));
    let closes_before = || {
        matches!(s.at(last).value.as_slice(), b"," | b";")
            && s.prev_non_whitespace(last).is_none_or(closes)
    };
    is_same_line && !closes(last) && !closes_before() && !is_annotation(v)
}

/// "// @phpstan-ignore" and "// phpcs:ignore"
fn is_annotation(comment: &[u8]) -> bool {
    let text = comment[2..].trim_ascii_start();
    if text.starts_with(b"@") && text.get(1).is_some_and(|c| !c.is_ascii_whitespace()) {
        return true;
    }
    let is_mark = |c: &u8| matches!(c, b' ' | b'\t' | b'/' | b'*' | b'#');
    let start = comment.iter().take_while(|c| is_mark(c)).count();
    let text = comment[start..].to_ascii_lowercase();
    [
        &b"phpcs:set"[..],
        b"phpcs:ignore",
        b"phpcs:disable",
        b"phpcs:enable",
    ]
    .iter()
    .any(|word| text.strip_prefix(b"@").unwrap_or(&text).starts_with(word))
}

const CONDITIONS: &[&[u8]] = &[
    b"if", b"elseif", b"switch", b"while", b"for", b"foreach", b"match",
];

/// The comment is in the parentheses of an if, loop, switch or match.
fn in_condition(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b")") {
            depth += 1;
        } else if s.is_punct(Some(j), b"(") && depth > 0 {
            depth -= 1;
        } else if s.is_punct(Some(j), b"(") && s.is_any_keyword(s.prev_meaningful(j), CONDITIONS) {
            return true;
        }
    }
    false
}

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    for i in (1..f.len()).filter(|&i| f.is_plain_comment(i)) {
        let text = f.content(i).strip_prefix(b"//").unwrap_or_default();
        let text = text.trim_ascii_start();
        let has_name = text.get(1).is_some_and(|c| !c.is_ascii_whitespace());
        if !text.starts_with(b"@") || !has_name || f.column(i) == 1 {
            continue;
        }
        let Some(last) = f.prev_non_space(i).filter(|&j| f.line(j) == f.line(i)) else {
            continue;
        };
        let closes = |j: Option<usize>| j.is_none_or(|j| f.is(j, b"}"));
        if closes(Some(last)) || f.is_any(last, &[b",", b";"]) && closes(f.prev_non_space(last)) {
            continue;
        }
        let owner = |open: usize| f.scopes().paren_owner(open);
        let parens = std::iter::successors(f.scopes().paren(i), |&open| f.scopes().paren(open));
        if !parens
            .into_iter()
            .any(|open| f.is_any_keyword(owner(open), CONDITIONS))
        {
            let message = "Annotations may not appear after statements";
            report.add(i, "AnnotationFound", message);
        }
    }
}
