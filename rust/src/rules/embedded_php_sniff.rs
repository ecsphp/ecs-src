use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile, ltrim, rtrim, spaces, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
use crate::phpcs_report::{CodingError, Report};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts the tags of a PHP block over several lines in HTML on lines of their own,
/// and one space and a ";" in one that takes a single line. Removes empty ones.
pub struct EmbeddedPhpSniff;

impl Fixer for EmbeddedPhpSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\EmbeddedPhpSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/PHP/EmbeddedPhpSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| f.kind(i) == Kind::OpenTag, fix_block)
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for open in (0..f.len()).filter(|&i| f.kind(i) == Kind::OpenTag) {
            let close = f.next(open, |i| f.kind(i) == Kind::CloseTag);
            let Some(close) = close.filter(|&close| f.line(close) == f.line(open)) else {
                continue;
            };
            let count = (open..close).filter(|&i| f.is(i, b";")).count();
            if count > 1 && f.is(f.prev_effective(close), b";") {
                let message =
                    format!("Inline PHP statement must contain a single statement; {count} found");
                report.add(open, "MultipleStatements", message);
            }
        }
        report.into_errors()
    }
}

fn fix_block(f: &PhpcsFixer, open: usize) {
    let close = f.next(open, |i| f.kind(i) == Kind::CloseTag);
    match close.filter(|&close| f.line(close) == f.line(open)) {
        Some(close) => fix_inline(f, open, close),
        None => fix_lines(f, open, close),
    }
}

fn is_tag_before(f: &PhpcsFile, open: usize) -> bool {
    (0..open).any(|i| f.kind(i) == Kind::OpenTag)
}

fn starts_body(f: &PhpcsFile, i: usize) -> bool {
    f.scopes().scopes[i].opener == Some(i)
}

fn ends_body(f: &PhpcsFile, i: usize) -> bool {
    f.scopes().scopes[i].closer == Some(i)
}

fn fix_lines(f: &PhpcsFixer, open: usize, close: Option<usize>) {
    if !is_tag_before(f, open) {
        return;
    }
    let Some(first) = f.next_non_space(open + 1) else {
        return;
    };
    if let Some(close) = close {
        if f.next_non_space(close + 1).is_none() {
            return;
        }
        if first == close {
            remove_block(f, open, close);
            return;
        }
    }
    let indent = place_first_content(f, open, first);
    place_open_tag(f, open);
    if let Some(close) = close {
        place_close_tag(f, open, first, close, indent);
    }
}

/// Returns the indent that the content gets.
fn place_first_content(f: &PhpcsFixer, open: usize, first: usize) -> Option<usize> {
    if f.line(first) == f.line(open) {
        f.changeset(|| {
            let tag = [rtrim(f.content(open)), f.eol, &spaces(line_indent(f, open))];
            f.replace(open, tag.concat());
            if f.is_space(open + 1) {
                f.clear(open + 1);
            }
        });
        return None;
    }
    if ends_body(f, first) {
        return None;
    }
    if f.line(first) > f.line(open) + 1 {
        clear_lines_between(f, open, first);
    }
    let indent = line_indent(f, open);
    let found = f.column(first) - 1;
    if found == 0 && indent > 0 {
        f.prepend(first, &spaces(indent));
    } else if found != indent {
        f.replace(first - 1, spaces(indent));
    }
    Some(indent)
}

fn clear_lines_between(f: &PhpcsFixer, start: usize, end: usize) {
    f.changeset(|| {
        for i in start + 1..end {
            if f.line(i) != f.line(start) && f.line(i) != f.line(end) {
                f.clear(i);
            }
        }
    });
}

fn place_open_tag(f: &PhpcsFixer, open: usize) {
    let last = f.prev_non_space(open).unwrap_or(0);
    let is_html = |i: usize| f.kind(i) == Kind::InlineHtml;
    let is_on_line = |i: usize| f.line(i) == f.line(open);
    let follows_content = (is_html(last) && !trim(f.content(last)).is_empty())
        || (last > 0 && !is_html(last - 1) && is_on_line(last - 1));
    if is_on_line(last) && follows_content {
        let indent = line_indent(f, last);
        f.changeset(|| {
            f.prepend(open, &[f.eol, &spaces(indent)].concat());
            if is_html(open - 1) && trim(f.content(open - 1)).is_empty() {
                f.clear(open - 1);
            }
        });
        return;
    }
    let before = (1..last)
        .rev()
        .find(|&i| !is_on_line(i) && !trim(f.content(i)).is_empty());
    let max = line_indent(f, before.map_or(0, |i| f.first_on_line(i))) + INDENT;
    if f.column(open) - 1 > max {
        f.replace(open - 1, spaces(max));
    }
}

fn place_close_tag(f: &PhpcsFixer, open: usize, first: usize, close: usize, indent: Option<usize>) {
    let last = f.prev_non_space(close).filter(|&i| i > open).unwrap_or(0);
    let after = f.next_non_space(close + 1);
    if f.line(last) == f.line(close) {
        let indent = indent.filter(|_| f.line(first) == f.line(last));
        let indent = indent.unwrap_or_else(|| line_indent(f, close));
        f.changeset(|| {
            if f.is_space(close - 1) {
                f.clear(close - 1);
            }
            f.prepend(close, &[f.eol, &spaces(indent)].concat());
        });
    } else if let Some(after) = after.filter(|&after| f.line(after) == f.line(close)) {
        f.changeset(|| {
            f.append(close, &[f.eol, &spaces(line_indent(f, close))].concat());
            if f.kind(after) == Kind::InlineHtml {
                f.replace(after, ltrim(f.content(after)));
            }
        });
    }
    if f.next(close + 1, |i| f.kind(i) == Kind::OpenTag).is_none() {
        return;
    }
    let last_code = f.prev_effective(close).filter(|&i| i > open).unwrap_or(0);
    if !ends_body(f, last_code) && f.line(last) + 1 < f.line(close) {
        clear_lines_between(f, last, close);
    }
}

fn fix_inline(f: &PhpcsFixer, open: usize, close: usize) {
    if f.next_non_space(open + 1) == Some(close) {
        remove_block(f, open, close);
        return;
    }
    if !f.is_space(open + 1) {
        f.append(open, b" ");
    } else if f.length(open + 1) != 1 {
        f.replace(open + 1, b" ");
    }
    let last = f.prev_effective(close).unwrap_or(open);
    if last > open && !starts_body(f, last) && !ends_body(f, last) && !f.is(last, b";") {
        f.append(last, b";");
    }
    let before = close - 1;
    let content = f.content(before);
    if f.is_space(before) {
        if f.length(before) != 1 {
            f.replace(before, b" ");
        }
    } else if f.kind(before) == Kind::Comment && content.ends_with(b" ") {
        if content.len() - rtrim(content).len() != 1 {
            f.replace(before, [rtrim(content), b" "].concat());
        }
    } else {
        f.prepend(close, b" ");
    }
}

fn remove_block(f: &PhpcsFixer, open: usize, close: usize) {
    f.changeset(|| {
        (open..=close).for_each(|i| f.clear(i));
        let ends_line = close + 1 < f.len() && f.line(close + 1) != f.line(close);
        if ends_line
            && open > 0
            && f.kind(open - 1) == Kind::InlineHtml
            && f.line(open - 1) == f.line(open)
            && f.column(open - 1) == 1
            && trim(f.content(open - 1)).is_empty()
        {
            f.clear(open - 1);
        }
    });
}

/// The columns before the text of the line that the token at i is on.
fn line_indent(f: &PhpcsFile, i: usize) -> usize {
    let line_start = |i: usize| f.prev(i + 1, |j| f.column(j) == 1).unwrap_or(0);
    let mut first = line_start(i);
    while first > 0 && f.is_plain_comment(first) && ltrim(f.content(first)) != f.content(first) {
        first = line_start(first - 1);
    }
    let content = f.content(first);
    let leading = content.len() - ltrim(content).len();
    let ends_heredoc = f.toks[first].heredoc && !f.orig(first).ends_with(b"\n");
    if f.is_space(first) {
        f.column(first + 1) - 1
    } else if f.kind(first) == Kind::InlineHtml || ends_heredoc {
        leading
    } else if f.doc(first) == Some(DocPart::Space) {
        leading.saturating_sub(1)
    } else {
        0
    }
}
