//! Doc comments as Slevomat looks them up and takes them apart.

use crate::phpdoc_parser::DocTag;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// PHP_CodeSniffer also takes "/**text */" for a doc comment.
pub fn is_doc(t: &Token) -> bool {
    t.kind == Kind::DocComment
        || t.kind == Kind::Comment && t.value.starts_with(b"/**") && t.value != b"/**/"
}

/// The last doc comment before i in the same statement.
pub fn doc_before(s: &Stream, i: usize) -> Option<usize> {
    (0..i)
        .rev()
        .take_while(|&j| !s.is_any_punct(Some(j), &[b";", b"{", b"}"]))
        .find(|&j| is_doc(s.at(j)))
}

/// What each line has after the blanks and the star at its start.
pub fn texts(doc: &[u8]) -> impl Iterator<Item = &[u8]> {
    let is_mark = |c: &u8| matches!(c, b'/' | b'*');
    let start = doc.iter().take_while(|c| is_mark(c)).count();
    let end = doc.iter().rposition(|c| !is_mark(c)).map_or(0, |p| p + 1);
    let body = doc.get(start..end).unwrap_or_default();
    let lines = body.split(|&c| c == b'\n').enumerate();
    lines.filter_map(|(at, line)| {
        let line = line.trim_ascii_start();
        let text = match line {
            [b'*', rest @ ..] if at > 0 => rest.trim_ascii_start(),
            _ => line,
        };
        (!text.is_empty()).then_some(text)
    })
}

pub fn has_description(doc: &[u8]) -> bool {
    texts(doc)
        .next()
        .is_some_and(|text| !text.starts_with(b"@") || is_phpcs_tag(text))
}

fn is_phpcs_tag(text: &[u8]) -> bool {
    text.get(..7)
        .is_some_and(|start| start.eq_ignore_ascii_case(b"@phpcs:"))
}

/// The end of the tag without the stars of "**/" and lines that have only a star.
pub fn text_end(doc: &[u8], tag: &DocTag) -> usize {
    let is_mark = |c: &u8| matches!(c, b'/' | b'*');
    let close = doc.iter().rposition(|c| !is_mark(c)).map_or(0, |p| p + 1);
    let mut end = tag.end.min(close);
    while let Some(line) = doc[tag.name.end..end].iter().rposition(|&c| c == b'\n') {
        let line = tag.name.end + line;
        let text = doc[line..end].trim_ascii();
        if !text
            .strip_prefix(b"*")
            .unwrap_or(text)
            .trim_ascii()
            .is_empty()
        {
            break;
        }
        end = line;
    }
    end
}

/// Takes the line of the doc comment at i with it, unless that has code before it.
pub fn remove_doc(s: &mut Stream, i: usize) {
    s.clear(i);
    if i == 0 {
        return;
    }
    let is_break = |c: &u8| *c == b'\n';
    if s.kind(i - 1) == Kind::Whitespace {
        let v = &s.at(i - 1).value;
        if let Some(line) = v.iter().rposition(is_break) {
            let before = v[..line].iter().rposition(is_break).map_or(0, |p| p + 1);
            // the line break of a line comment stays
            let is_kept = before == 0 && i > 1 && s.at(i - 2).is_line_comment();
            let follows_break = i + 1 < s.len() && s.at(i + 1).value.contains(&b'\n');
            if !is_kept || follows_break {
                let v = v[..before].to_vec();
                s.set_value(i - 1, v);
            }
            return;
        }
    }
    let starts_line = match s.kind(i - 1) {
        Kind::Whitespace => i < 2 || s.at(i - 2).value.ends_with(b"\n"),
        _ => s.at(i - 1).value.ends_with(b"\n"),
    };
    if i + 1 == s.len() || s.kind(i + 1) != Kind::Whitespace {
        return;
    }
    let v = &s.at(i + 1).value;
    let rest = match v.iter().position(is_break) {
        Some(line) if starts_line => v[line + 1..].to_vec(),
        None => Vec::new(),
        _ => return,
    };
    if starts_line && s.kind(i - 1) == Kind::Whitespace {
        s.clear(i - 1);
    }
    s.set_value(i + 1, rest);
}
