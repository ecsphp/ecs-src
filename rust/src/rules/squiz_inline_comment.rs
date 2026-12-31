use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::after_last_break;
use crate::phpcs::is_annotation;
use crate::phpcs_comments::first_char;
use crate::phpcs_file::{DocPart, PhpcsFile, trim};
use crate::phpcs_report::{CodingError, Report, find};
use crate::statements::{breaks_between, with_joined_space};
use crate::stream::Stream;
use crate::token::Kind;

/// Starts line comments with "// ", removes empty ones and the blank line after one.
pub struct SquizInlineComment;

impl Fixer for SquizInlineComment {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\InlineCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/InlineCommentSniff.php")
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
        with_joined_space(s, |s| {
            let mut changed = false;
            while fix_comments(s) {
                changed = true;
            }
            changed
        })
    }
}

enum Edit {
    Set(usize, Vec<u8>),
    Remove(usize),
}

fn fix_comments(s: &mut Stream) -> bool {
    let is_comment = |i: usize| s.kind(i) == Kind::Comment && !is_annotation(&s.at(i).value);
    let is_slash_comment = |i: usize| is_comment(i) && s.at(i).value.starts_with(b"//");
    let mut edits = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let first = i;
        i += 1;
        if is_comment(first) && s.at(first).value.starts_with(b"#") {
            edits.push(Edit::Set(first, with_prefix(&s.at(first).value, b"# \t")));
        }
        let prev = s.prev_non_whitespace(first);
        let follows_code = prev.is_some_and(|p| breaks_between(s, p, first) == 0);
        if !is_slash_comment(first) || follows_code && s.is_punct(prev, b"}") {
            continue;
        }
        let mut last = first;
        let mut is_empty = true;
        loop {
            let text = &s.at(last).value[2..];
            if !text.trim_ascii().is_empty() {
                is_empty = false;
                let is_spaced = matches!(text, [b' ', c, ..] if !matches!(c, b' ' | b'\t'));
                if !is_spaced {
                    edits.push(Edit::Set(last, with_prefix(&s.at(last).value, b"/\t ")));
                }
            }
            match s.next_non_whitespace(last) {
                Some(next) if is_slash_comment(next) && breaks_between(s, last, next) == 1 => {
                    last = next;
                }
                _ => break,
            }
        }
        i = last + 1;
        if is_empty {
            edits.push(Edit::Remove(first));
            continue;
        }
        if let Some(next) = s.next_non_whitespace(last)
            && !follows_code
            && s.kind(next) != Kind::DocComment
            && breaks_between(s, last, next) > 1
        {
            let space = &s.at(last + 1).value;
            let line_end = space
                .iter()
                .position(|&c| c == b'\n')
                .map_or(0, |at| at + 1);
            let value = [&space[..line_end], after_last_break(space)].concat();
            edits.push(Edit::Set(last + 1, value));
        }
    }
    let changed = !edits.is_empty();
    for edit in edits.into_iter().rev() {
        match edit {
            Edit::Set(i, value) => s.set_value(i, value),
            Edit::Remove(i) => remove_comment(s, i),
        }
    }
    changed
}

fn with_prefix(comment: &[u8], padding: &[u8]) -> Vec<u8> {
    let start = comment.iter().position(|c| !padding.contains(c));
    [b"// ", &comment[start.unwrap_or(comment.len())..]].concat()
}

/// Removes the comment with the line break that ends it.
fn remove_comment(s: &mut Stream, i: usize) {
    if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
        let space = &s.at(i + 1).value;
        let end = space
            .iter()
            .position(|&c| c == b'\n')
            .map_or(0, |at| at + 1);
        let rest = space[end..].to_vec();
        s.set_value(i + 1, rest);
    }
    s.remove_and_merge_space(i);
    if i < s.len() && s.at(i).value.is_empty() {
        s.remove_at(i);
    }
}

/// Doc comments of these are no inline comments.
const DOCUMENTED: &[&[u8]] = &[
    b"class",
    b"interface",
    b"trait",
    b"enum",
    b"function",
    b"public",
    b"private",
    b"protected",
    b"final",
    b"static",
    b"abstract",
    b"readonly",
    b"const",
    b"include",
    b"include_once",
    b"require",
    b"require_once",
];

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    let mut i = 0;
    while i < f.len() {
        if f.doc(i) == Some(DocPart::Open) {
            report_doc_comment(f, report, i);
        } else if f.is_plain_comment(i) && f.content(i).starts_with(b"//") {
            i = report_comment(f, report, i);
        }
        i += 1;
    }
}

fn report_doc_comment(f: &PhpcsFile, report: &mut Report, open: usize) {
    let mut next = f.next_effective(open + 1);
    while let Some(i) = next.filter(|&i| f.kind(i) == Kind::AttributeStart) {
        next = f.next_effective(f.closer(i).unwrap_or(i) + 1);
    }
    let prev = f.prev_effective(open).unwrap_or(0);
    let is_first = f.kind(prev) == Kind::OpenTag && !f.orig(prev).starts_with(b"<?=");
    if !is_first && !f.is_any_keyword(next, DOCUMENTED) && f.orig(open) == b"/**" {
        let message = "Inline doc block comments are not allowed; use \"/* Comment */\" or \"// Comment\" instead";
        report.add(open, "DocBlock", message);
    }
}

/// Checks the comment that starts at first and returns its last line.
fn report_comment(f: &PhpcsFile, report: &mut Report, first: usize) -> usize {
    let prev = f.prev_non_space(first).unwrap_or(0);
    if f.line(prev) == f.line(first) && f.is(prev, b"}") {
        return first;
    }
    let mut last = first;
    let mut text = trim(&f.content(first)[2..]).to_vec();
    while let Some(next) = f.next_non_space(last + 1)
        && f.is_plain_comment(next)
        && f.content(next).starts_with(b"//")
        && f.line(next) == f.line(last) + 1
    {
        text.extend_from_slice(trim(&f.content(next)[2..]));
        last = next;
    }
    let Some(start) = first_char(&text) else {
        return last;
    };
    if start.is_lowercase() {
        let message = "Inline comments must start with a capital letter";
        report.add(first, "NotCapital", message);
    }
    if start.is_alphabetic()
        && !text.ends_with(b".")
        && !text.ends_with(b"!")
        && !text.ends_with(b"?")
    {
        let message =
            "Inline comments must end in full-stops, exclamation marks, or question marks";
        report.add(last, "InvalidEndChar", message);
    }
    last
}
