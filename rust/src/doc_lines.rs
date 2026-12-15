//! A doc comment as lines with their line breaks, and its annotations, like
//! PHP-CS-Fixer's DocBlock.

use crate::text::{is_space, leading_space_len};

/// The lines, first to last, of a tag and the text that belongs to it.
pub struct Annotation {
    pub start: usize,
    pub end: usize,
}

/// Each line keeps all line breaks after it.
pub fn split_lines(v: &[u8]) -> Vec<Vec<u8>> {
    let is_break = |c: &u8| matches!(c, b'\n' | b'\r');
    let mut lines = Vec::new();
    let mut rest = v;
    while !rest.is_empty() {
        let text = rest.iter().take_while(|c| !is_break(c)).count();
        let end = text + rest[text..].iter().take_while(|c| is_break(c)).count();
        lines.push(rest[..end].to_vec());
        rest = &rest[end..];
    }
    lines
}

/// What follows each "*" and the space after it.
fn after_stars(line: &[u8]) -> impl Iterator<Item = &[u8]> {
    line.iter()
        .enumerate()
        .filter(|&(_, &c)| c == b'*')
        .map(|(star, _)| {
            let rest = &line[star + 1..];
            &rest[leading_space_len(rest)..]
        })
}

/// The name of the first tag in the lines; empty when text follows it directly.
pub fn tag_name(lines: &[Vec<u8>]) -> Vec<u8> {
    let v = lines.concat();
    let is_name = |c: u8| matches!(c, b'_' | b'-') || c.is_ascii_alphanumeric();
    let names = v.iter().enumerate().filter(|&(_, &c)| c == b'@');
    let Some((start, len)) = names
        .map(|(at, _)| {
            (
                at + 1,
                v[at + 1..].iter().take_while(|&&c| is_name(c)).count(),
            )
        })
        .find(|&(_, len)| len > 0)
    else {
        return Vec::new();
    };
    let ends = |c: u8| is_space(c) || matches!(c, b'(' | 0x0b);
    if v.get(start + len).is_some_and(|&c| !ends(c)) {
        return Vec::new();
    }
    v[start..start + len].to_vec()
}

pub fn has_tag(line: &[u8]) -> bool {
    after_stars(line).any(|rest| rest.starts_with(b"@"))
}

/// The line holds more than space, "*" and "/".
pub fn has_text(line: &[u8]) -> bool {
    after_stars(line).any(|rest| !rest.is_empty())
        && !line
            .iter()
            .all(|&c| is_space(c) || matches!(c, b'*' | b'/' | 0x0b))
}

pub fn annotations(lines: &[Vec<u8>]) -> Vec<Annotation> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < lines.len() {
        if !has_tag(&lines[start]) {
            start += 1;
            continue;
        }
        let mut next = start + 1;
        while next < lines.len() && !has_tag(&lines[next]) {
            // a blank line belongs to the annotation when its text goes on after it
            let goes_on = has_text(&lines[next])
                || lines
                    .get(next + 1)
                    .is_some_and(|line| has_text(line) && !has_tag(line));
            if !goes_on {
                break;
            }
            next += 1;
        }
        out.push(Annotation {
            start,
            end: next - 1,
        });
        start = next;
    }
    out
}
