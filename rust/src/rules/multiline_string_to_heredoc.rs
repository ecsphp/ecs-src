use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, split_binary_prefix};

use super::heredoc_closing_marker::would_close;

/// Turns quoted strings that span lines into a heredoc or nowdoc.
pub struct MultilineStringToHeredoc;

impl Fixer for MultilineStringToHeredoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\MultilineStringToHeredocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/MultilineStringToHeredocFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.at(i).is_literal() {
                if let Some(v) = to_heredoc(&s.at(i).value) {
                    s.set_value(i, v);
                    changed = true;
                }
            } else if s.kind(i) == Kind::String
                && s.at(i).part == Part::Head
                && split_binary_prefix(&s.at(i).value).1.starts_with(b"\"")
                && let Some(chunks) = chunks(s, i)
            {
                changed |= convert_interpolated(s, &chunks);
                // strings in its expressions stay
                i = chunks.last().copied().unwrap_or(i);
            }
            i += 1;
        }
        changed
    }
}

fn to_heredoc(v: &[u8]) -> Option<Vec<u8>> {
    let (_, v) = split_binary_prefix(v);
    let quote = *v.first()?;
    if !matches!(quote, b'\'' | b'"') || v.len() < 2 || !v.ends_with(&[quote]) {
        return None;
    }
    let is_single = quote == b'\'';
    let body = unescape(&v[1..v.len() - 1], is_single);
    if !spans_lines(&body) {
        return None;
    }
    let marker = new_marker(&body);
    let label_quote: &[u8] = if is_single { b"'" } else { b"" };
    let label = [label_quote, &marker, label_quote].concat();
    Some([&b"<<<"[..], &label, b"\n", &body, b"\n", &marker].concat())
}

/// The tokens with the text of the interpolated string that starts at head.
pub(super) fn chunks(s: &Stream, head: usize) -> Option<Vec<usize>> {
    let mut chunks = vec![head];
    let mut depth = 0;
    for i in head + 1..s.len() {
        let t = s.at(i);
        match t.part {
            _ if t.kind != Kind::String => {}
            Part::Head => depth += 1,
            Part::Mid if depth == 0 => chunks.push(i),
            Part::Tail if depth == 0 => {
                chunks.push(i);
                return Some(chunks);
            }
            Part::Tail => depth -= 1,
            _ => {}
        }
    }
    None
}

fn convert_interpolated(s: &mut Stream, chunks: &[usize]) -> bool {
    let [head, between @ .., tail] = chunks else {
        return false;
    };
    let (_, start) = split_binary_prefix(&s.at(*head).value);
    let Some(end) = s.at(*tail).value.strip_suffix(b"\"") else {
        return false;
    };
    let (start, end) = (start[1..].to_vec(), end.to_vec());
    let mut body = start.clone();
    for t in &s.tokens()[head + 1..*tail] {
        body.extend_from_slice(&t.value);
    }
    body.extend_from_slice(&end);
    if !spans_lines(&body) {
        return false;
    }
    let marker = new_marker(&body);
    let start = unescape(&start, false);
    s.set_value(*head, [&b"<<<"[..], &marker, b"\n", &start].concat());
    for &i in between {
        let text = unescape(&s.at(i).value, false);
        s.set_value(i, text);
    }
    s.set_value(*tail, [&unescape(&end, false)[..], b"\n", &marker].concat());
    true
}

fn spans_lines(body: &[u8]) -> bool {
    body.iter().any(|c| matches!(c, b'\n' | b'\r'))
}

/// Drops the backslashes that only the quotes need.
fn unescape(v: &[u8], is_single: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        match (v[i], v.get(i + 1)) {
            (b'\\', Some(b'\\')) => {
                out.extend_from_slice(if is_single { b"\\" } else { b"\\\\" });
                i += 1;
            }
            (b'\\', Some(b'\'')) if is_single => {}
            (b'\\', Some(b'"')) if !is_single => {}
            (c, _) => out.push(c),
        }
        i += 1;
    }
    out
}

fn new_marker(body: &[u8]) -> Vec<u8> {
    let mut marker = b"EOD".to_vec();
    while would_close(body, &marker) {
        marker.push(b'_');
    }
    marker
}
