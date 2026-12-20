use crate::class_statements::line_before;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{expand_tabs, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Aligns the stars of a doc comment and puts a space after them: "*Text" to "* Text".
pub struct DocCommentAlignment;

impl Fixer for DocCommentAlignment {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\DocCommentAlignmentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/DocCommentAlignmentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !s.at(i).has_newline() || !is_target(s, i) {
                continue;
            }
            let column = expand_tabs(&line_before(s, i), 0).1 + 1;
            let aligned = align(&s.at(i).value, eol, column);
            if aligned != s.at(i).value {
                s.set_value(i, aligned);
                changed = true;
            }
        }
        changed
    }
}

/// The doc comment at i documents a declaration, or is the first in the file.
fn is_target(s: &Stream, i: usize) -> bool {
    const KEYWORDS: &[&[u8]] = &[
        b"public",
        b"public(set)",
        b"protected",
        b"protected(set)",
        b"private",
        b"private(set)",
        b"class",
        b"interface",
        b"enum",
        b"function",
        b"static",
        b"abstract",
        b"final",
        b"var",
        b"readonly",
    ];
    let next = s.next_meaningful(i);
    if s.is_any_keyword(next, KEYWORDS)
        || (s.is_keyword(next, b"case") && next.is_some_and(|n| is_enum_case(s, n)))
    {
        return true;
    }
    s.prev_meaningful(i)
        .is_some_and(|p| s.kind(p) == Kind::OpenTag && s.at(p).value.eq_ignore_ascii_case(b"<?php"))
}

fn is_enum_case(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth == 0 {
                return s.is_keyword(s.brace_owner(j), b"enum");
            }
            depth -= 1;
        }
    }
    false
}

/// Puts the stars in the given column, counted from 0.
fn align(doc: &[u8], eol: &[u8], column: usize) -> Vec<u8> {
    let is_mark = |c: &u8| matches!(c, b'/' | b'*');
    let Some(start) = doc.iter().position(|c| !is_mark(c)) else {
        return doc.to_vec();
    };
    let end = doc
        .iter()
        .rposition(|c| !is_mark(c))
        .map_or(start, |p| p + 1);
    let is_aligned = |indent: &[u8]| expand_tabs(indent, 0).1 == column;

    let mut out = doc[..start].to_vec();
    let mut lines = split_lines(&doc[start..end], eol);
    out.extend_from_slice(lines.remove(0));
    let count = lines.len();
    for (n, line) in lines.into_iter().enumerate() {
        out.extend_from_slice(eol);
        let blanks = line.iter().take_while(|&&c| is_blank(c)).count();
        let (indent, content) = line.split_at(blanks);
        let is_closing = n + 1 == count && content.is_empty();
        if !content.starts_with(b"*") && !is_closing {
            out.extend_from_slice(line);
            continue;
        }
        if is_aligned(indent) {
            out.extend_from_slice(indent);
        } else {
            out.resize(out.len() + column, b' ');
        }
        let Some((star, text)) = content.split_first() else {
            continue;
        };
        out.push(*star);
        let gap = text.iter().take_while(|&&c| is_blank(c)).count();
        if text.is_empty() {
            continue;
        }
        if gap == 0 || (gap_is_wrong(&text[..gap]) && starts_tag(&text[gap..])) {
            out.push(b' ');
            out.extend_from_slice(&text[gap..]);
        } else {
            out.extend_from_slice(text);
        }
    }
    out.extend_from_slice(&doc[end..]);
    out
}

fn gap_is_wrong(gap: &[u8]) -> bool {
    gap != b" "
}

fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t')
}

fn starts_tag(text: &[u8]) -> bool {
    matches!(text, [b'@', c, ..] if !matches!(c, b' ' | b'\t' | b'\r' | b'\n'))
        && !text
            .get(..7)
            .is_some_and(|tag| tag.eq_ignore_ascii_case(b"@phpcs:"))
}

fn split_lines<'a>(v: &'a [u8], eol: &[u8]) -> Vec<&'a [u8]> {
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(p) = v[start..].windows(eol.len()).position(|w| w == eol) {
        out.push(&v[start..start + p]);
        start += p + eol.len();
    }
    out.push(&v[start..]);
    out
}
