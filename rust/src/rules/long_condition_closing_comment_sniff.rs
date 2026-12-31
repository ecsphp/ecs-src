use std::path::Path;

use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{is_annotation, line_end};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, find, text};
use crate::sniff_options::int;
use crate::statements::{braces, breaks_between, condition};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comment like "//end if" after a control structure of 20 lines or more.
#[derive(Clone)]
pub struct LongConditionClosingCommentSniff {
    pub line_limit: i64,
    /// The comment, with "%s" for the keyword.
    pub comment_format: String,
}

impl Default for LongConditionClosingCommentSniff {
    fn default() -> Self {
        Self {
            line_limit: 20,
            comment_format: "//end %s".to_string(),
        }
    }
}

impl Fixer for LongConditionClosingCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\LongConditionClosingCommentSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/LongConditionClosingCommentSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        rule.line_limit = int(options, "lineLimit", rule.line_limit);
        if let Some(format) = options.get("commentFormat").and_then(Value::as_str) {
            rule.comment_format = format.to_string();
        }
        Some(Box::new(rule))
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        find(self.name(), f, path, |f, report| self.report(f, report))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut changed = false;
        // a comment of one structure can end the line of another
        for _ in 0..50 {
            let mut edits: Vec<Edit> = (0..s.len())
                .filter_map(|i| self.comment_edit(s, i))
                .collect();
            if edits.is_empty() {
                break;
            }
            edits.sort_by_key(|edit| edit.at);
            for edit in edits.into_iter().rev() {
                edit.apply(s, eol);
            }
            relex(s);
            changed = true;
        }
        changed
    }
}

struct Edit {
    /// The comment to replace, or the token that the new one follows.
    at: usize,
    is_new: bool,
    comment: Vec<u8>,
}

impl Edit {
    fn apply(self, s: &mut Stream, eol: &[u8]) {
        let mut at = self.at;
        if self.is_new {
            at += 1;
            s.insert_at(at, Token::new(Kind::Comment, self.comment));
        } else {
            s.set_value(at, self.comment);
        }
        let next = (at + 1..s.len()).find(|&i| s.kind(i) != Kind::Whitespace);
        let is_open = next.is_some_and(|next| breaks_between(s, at, next) == 0);
        if is_open {
            s.insert_at(at + 1, Token::new(Kind::Whitespace, eol));
        }
    }
}

impl LongConditionClosingCommentSniff {
    fn comment_edit(&self, s: &Stream, i: usize) -> Option<Edit> {
        let (open, close) = body(s, i)?;
        let end = last_end(s, i, close)?;
        let mut at = end;
        if s.is_keyword(Some(i), b"match") {
            let next = s.next_non_whitespace(end);
            at = next
                .filter(|_| s.is_any_punct(next, &[b";", b","]))
                .unwrap_or(end);
        }
        let keyword = String::from_utf8_lossy(&s.at(i).value);
        let comment = self.comment_format.replacen("%s", &keyword, 1).into_bytes();
        let is_comment = |&j: &usize| s.kind(j) == Kind::Comment && !is_annotation(&s.at(j).value);
        let found = (at..s.len())
            .take_while(|&j| !s.at(j).has_newline() || is_comment(&j))
            .find(is_comment);
        if let Some(found) = found {
            let is_same = s.at(found).value.trim_ascii() == comment;
            return (!is_same).then_some(Edit {
                at: found,
                is_new: false,
                comment,
            });
        }
        (breaks_between(s, open, end) as i64 >= self.line_limit).then_some(Edit {
            at,
            is_new: true,
            comment,
        })
    }
}

/// The braces of the control structure at i.
fn body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let is_else_if =
        s.is_keyword(Some(i), b"if") && s.is_keyword(s.prev_non_whitespace(i), b"else");
    if is_else_if {
        return None;
    }
    if s.is_any_keyword(
        Some(i),
        &[b"if", b"switch", b"for", b"foreach", b"while", b"match"],
    ) {
        return condition(s, i).and_then(|_| braces(s, i));
    }
    if s.is_keyword(Some(i), b"try") {
        return braces(s, i);
    }
    if s.is_keyword(Some(i), b"case") {
        return case_braces(s, i);
    }
    None
}

fn case_braces(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let mut j = i + 1;
    while j < s.len() && !s.is_any_punct(Some(j), &[b":", b";"]) {
        if s.kind(j) == Kind::CloseTag || s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            return None;
        }
        if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            j = s.match_forward(j)?;
        }
        j += 1;
    }
    let open = s.next_meaningful(j)?;
    s.is_punct(Some(open), b"{")
        .then(|| s.match_forward(open))?
        .map(|close| (open, close))
}

/// The "}" of the last branch of an if or try; None when a branch after an
/// "elseif" has no braces.
fn last_end(s: &Stream, i: usize, close: usize) -> Option<usize> {
    let words: &[&[u8]] = match s.at(i).value.to_ascii_lowercase().as_slice() {
        b"if" => &[b"else", b"elseif"],
        b"try" => &[b"catch", b"finally"],
        _ => &[],
    };
    let mut end = close;
    while let Some(next) = s.next_non_whitespace(end) {
        if !s.is_any_keyword(Some(next), words) {
            break;
        }
        let nested = s
            .next_non_whitespace(next)
            .filter(|&n| s.is_keyword(Some(next), b"else") && s.is_keyword(Some(n), b"if"));
        match braces(s, nested.unwrap_or(next)) {
            Some((_, close)) => end = close,
            None if s.is_keyword(Some(next), b"elseif") => return None,
            None => break,
        }
    }
    Some(end)
}

impl LongConditionClosingCommentSniff {
    /// Reports the space before the comments.
    fn report(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = &f.scopes().scopes;
        for i in (0..f.len()).filter(|&i| f.is(i, b"}")) {
            let Some(keyword) = scopes[i].condition else {
                continue;
            };
            let Some((end, line)) = end_of(f, keyword, i) else {
                continue;
            };
            let comment = f.next(end, |j| f.is_plain_comment(j));
            if comment.is_some_and(|j| f.line(j) == line && j != end + 1) {
                let expected = self.comment_format.replacen("%s", &text(f, keyword), 1);
                let message =
                    format!("Space found before closing comment; expected \"{expected}\"");
                report.add(end, "SpacingBefore", message);
            }
        }
    }
}

/// The end of the structure, that its comment follows, and the line of its last
/// "}".
fn end_of(f: &PhpcsFile, keyword: usize, close: usize) -> Option<(usize, usize)> {
    let is_else_if =
        f.is_keyword(keyword, b"if") && f.is_keyword(f.prev_non_space(keyword), b"else");
    let words: &[&[u8]] = &[
        b"if", b"switch", b"for", b"foreach", b"while", b"match", b"try", b"case",
    ];
    if is_else_if || !f.is_any_keyword(keyword, words) {
        return None;
    }
    let closer = |i: usize| f.scopes().scopes[i].closer;
    let branches: &[&[u8]] = if f.is_keyword(keyword, b"if") {
        &[b"else", b"elseif"]
    } else if f.is_keyword(keyword, b"try") {
        &[b"catch", b"finally"]
    } else {
        &[]
    };
    let mut end = close;
    while let Some(mut next) = f.next_non_space(end + 1) {
        if !f.is_any_keyword(next, branches) {
            break;
        }
        if f.is_keyword(next, b"else") && closer(next).is_none() {
            let nested = f.next_non_space(next + 1);
            let nested = nested.filter(|&j| f.is_keyword(j, b"if") && closer(j).is_some());
            let Some(nested) = nested else {
                break;
            };
            next = nested;
        }
        end = closer(next)?;
    }
    let line = f.line(end);
    if f.is_keyword(keyword, b"match") {
        let next = f.next_non_space(end + 1);
        end = next.filter(|&j| f.is_any(j, &[b";", b","])).unwrap_or(end);
    }
    Some((end, line))
}
