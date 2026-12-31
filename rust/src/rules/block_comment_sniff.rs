use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::TAB_WIDTH;
use crate::phpcs_comments::starts_lower;
use crate::phpcs_file::{DocPart, PhpcsFile, ltrim, spaces, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_report::{CodingError, Report, find};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns a doc comment inside of code into a plain one and a "/* */" of one line
/// into a "//", drops empty ones and aligns the lines of the others.
pub struct BlockCommentSniff;

impl Fixer for BlockCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\BlockCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/BlockCommentSniff.php")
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
        fix_file(s, |f| {
            for i in 0..f.len() {
                if f.doc(i) == Some(DocPart::Open) {
                    fix_doc_comment(f, i);
                } else if f.is_plain_comment(i) && f.content(i).starts_with(b"/*") {
                    fix_comment(f, i);
                }
            }
        })
    }
}

fn fix_doc_comment(f: &PhpcsFixer, open: usize) {
    let mut next = f.next_effective(open + 1);
    while let Some(i) = next.filter(|&i| f.kind(i) == Kind::AttributeStart) {
        next = f.next_effective(f.closer(i).unwrap_or(i) + 1);
    }
    let documented: &[&[u8]] = &[
        b"public",
        b"private",
        b"protected",
        b"public(set)",
        b"protected(set)",
        b"private(set)",
        b"class",
        b"interface",
        b"trait",
        b"enum",
        b"final",
        b"static",
        b"abstract",
        b"const",
        b"var",
        b"readonly",
    ];
    if next.is_some_and(|i| f.is_any_keyword(i, documented) || f.is_named_function(i)) {
        return;
    }
    let prev = f.prev_effective(open).unwrap_or(0);
    if f.kind(prev) == Kind::OpenTag && !f.orig(prev).starts_with(b"<?=") {
        return;
    }
    f.replace(open, b"/*");
    let close = f.next(open + 1, |i| f.doc(i) == Some(DocPart::Close));
    if let Some(close) = close.filter(|&close| f.content(close) != b"*/") {
        f.replace(close, b"*/");
    }
}

/// The lines of the comment and their text without line breaks.
fn block_lines(f: &PhpcsFile, start: usize) -> (Vec<usize>, Vec<u8>) {
    let mut lines = vec![start];
    let mut text = f.content(start).to_vec();
    let mut last = start;
    while let Some(next) = f.next_non_space(last + 1)
        && f.kind(next) == Kind::Comment
        && f.line(next) == f.line(last) + 1
    {
        lines.push(next);
        text.extend_from_slice(f.content(next));
        last = next;
        if f.content(next).ends_with(b"*/") {
            break;
        }
    }
    text.retain(|c| !f.eol.contains(c));
    (lines, text)
}

fn is_mark(c: &u8) -> bool {
    matches!(c, b'/' | b'*' | b' ' | b'\t')
}

fn fix_comment(f: &PhpcsFixer, start: usize) {
    let (lines, text) = block_lines(f, start);
    let last = lines[lines.len() - 1];
    let Some(from) = text.iter().position(|c| !is_mark(c)) else {
        f.changeset(|| (start..=last).for_each(|i| f.clear(i)));
        return;
    };
    let to = text.iter().rposition(|c| !is_mark(c)).unwrap_or(from);

    if lines.len() == 1 {
        let next = f.next_effective(start + 1).unwrap_or(0);
        if f.line(start) != f.line(next) {
            f.replace(start, [b"// ", &text[from..=to], f.eol].concat());
        }
        return;
    }

    let first = f.content(start);
    if !matches!(trim(first), b"/*" | b"/**") {
        let indent = if start > 0 && f.is_space(start - 1) {
            f.orig(start - 1)
        } else {
            b""
        };
        let (open, rest) = first.split_at(if first.starts_with(b"/**") { 3 } else { 2 });
        f.replace(start, [open, f.eol, indent, rest].concat());
        return;
    }
    align_lines(f, &lines);
}

/// Aligns the "*" of each line with the first one, or the text behind it.
fn align_lines(f: &PhpcsFixer, lines: &[usize]) {
    let star = f.column(lines[0]);
    let mut has_stars = false;
    let last = lines.len() - 1;
    for (n, &i) in lines.iter().enumerate().skip(1) {
        let text = ltrim(f.content(i));
        let found = f.content(i).len() - text.len();
        if text.is_empty() {
            if n == 1 {
                f.clear(i);
            }
            continue;
        }
        let mut expected = star + 3;
        if n == last && n > 1 {
            if !matches!(text, b"*/" | b"**/") {
                return;
            }
            expected = if has_stars { star } else { star - 1 };
        } else if text[0] == b'*' {
            has_stars = true;
            expected = star;
        }
        if found < expected || (found > expected && (n == 1 || n == last)) {
            f.replace(i, [&padding(f.orig(i), expected), text].concat());
        }
    }
}

/// Columns of space, with tabs where the line has some.
fn padding(line: &[u8], columns: usize) -> Vec<u8> {
    if !line.starts_with(b"\t") {
        return spaces(columns);
    }
    let mut out = vec![b'\t'; columns / TAB_WIDTH];
    out.resize(out.len() + columns % TAB_WIDTH, b' ');
    out
}

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    for i in 0..f.len() {
        if f.is_plain_comment(i) && f.content(i).starts_with(b"/*") {
            report_comment(f, report, i);
        }
    }
}

fn report_comment(f: &PhpcsFile, report: &mut Report, start: usize) {
    let (lines, text) = block_lines(f, start);
    if text.iter().all(is_mark) {
        return;
    }
    let last = lines[lines.len() - 1];
    if lines.len() == 1 {
        let next = f.next_effective(start + 1).unwrap_or(0);
        if f.line(start) == f.line(next) {
            let message =
                "Single line block comment not allowed; use inline (\"// text\") comment instead";
            report.add(start, "SingleLine", message);
        }
        return;
    }
    if !matches!(trim(f.content(start)), b"/*" | b"/**") {
        return;
    }
    if starts_lower(ltrim(f.content(lines[1]))) {
        let message = "Block comments must start with a capital letter";
        report.add(lines[1], "NoCapital", message);
    }
    if !matches!(ltrim(f.content(last)), b"*/" | b"**/") {
        let message = "Comment closer must be on a new line";
        report.add(last, "CloserSameLine", message);
    }
    let before = f.prev_non_space(start).unwrap_or(0);
    let lines_before = f.line(start) - f.line(before);
    let scope = f.scopes().scopes[before];
    let starts_block = scope.opener == Some(before) && scope.closer.is_some();
    if starts_block || f.kind(before) == Kind::OpenTag {
        if lines_before != 1 {
            let message = "Empty line not required before block comment";
            report.add(start, "HasEmptyLineBefore", message);
        }
    } else if lines_before < 2 {
        let message = "Empty line required before block comment";
        report.add(start, "NoEmptyLineBefore", message);
    }
    let after = f.next_non_space(last + 1);
    if after.is_some_and(|after| f.line(after) < f.line(last) + 2) {
        let message = "Empty line required after block comment";
        report.add(last, "NoEmptyLineAfter", message);
    }
}
