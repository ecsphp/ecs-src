//! Function and class bodies and their blank lines, like PHP_CodeSniffer's scopes.

use crate::stream::Stream;
use crate::token::{Kind, Part};

/// The "{" and "}" of the function or closure whose keyword is at i.
pub fn function_body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !s.is_keyword(Some(i), b"function") {
        return None;
    }
    let mut open = s.next_meaningful(i)?;
    if s.at(open).value == b"&" {
        open = s.next_meaningful(open)?;
    }
    if s.kind(open) == Kind::Ident {
        open = s.next_meaningful(open)?;
    }
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    let brace = next_brace(s, open)?;
    Some((brace, s.match_forward(brace)?))
}

/// The "{" of the class, interface, trait or enum whose keyword is at i.
pub fn class_body_open(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_class_like(i) || is_named_argument(s, i) {
        return None;
    }
    let is_name = |n: usize| s.kind(n) == Kind::Ident;
    if s.is_keyword(Some(i), b"enum") && !s.next_meaningful(i).is_some_and(is_name) {
        return None;
    }
    next_brace(s, i)
}

/// "class" in "foo(class: 1)".
fn is_named_argument(s: &Stream, i: usize) -> bool {
    s.is_punct(s.next_meaningful(i), b":") && s.is_any_punct(s.prev_meaningful(i), &[b"(", b","])
}

/// The first "{" from i on that is in no parentheses, in the same statement.
fn next_brace(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i;
    while j < s.len() {
        if s.kind(j) == Kind::Punct {
            match s.at(j).value.as_slice() {
                b"(" => j = s.match_forward(j)?,
                b"{" => return Some(j),
                b";" | b"}" => return None,
                _ => {}
            }
        }
        j += 1;
    }
    None
}

/// What the brackets around a token say about it: enter gives the answer inside
/// the bracket at an index, from the answer around it.
pub fn inside_brackets(s: &Stream, enter: impl Fn(usize, bool) -> bool) -> Vec<bool> {
    let closers = closers(s);
    let mut stack: Vec<(usize, bool)> = Vec::new();
    let mut out = Vec::with_capacity(s.len());
    for (i, closer) in closers.iter().enumerate() {
        while stack.last().is_some_and(|&(close, _)| close <= i) {
            stack.pop();
        }
        let around = stack.last().is_some_and(|&(_, inside)| inside);
        out.push(around);
        if let Some(close) = *closer {
            stack.push((close, enter(i, around)));
        }
    }
    out
}

/// The closing bracket of every opening one, each type paired on its own.
fn closers(s: &Stream) -> Vec<Option<usize>> {
    let mut out = vec![None; s.len()];
    let mut open: [Vec<usize>; 3] = Default::default();
    for (i, in_string) in in_strings(s).into_iter().enumerate() {
        if s.kind(i) != Kind::Punct || in_string {
            continue;
        }
        let (bracket, opens) = match s.at(i).value.as_slice() {
            b"(" => (0, true),
            b"[" => (1, true),
            b"{" => (2, true),
            b")" => (0, false),
            b"]" => (1, false),
            b"}" => (2, false),
            _ => continue,
        };
        if opens {
            open[bracket].push(i);
        } else if let Some(o) = open[bracket].pop() {
            out[o] = Some(i);
        }
    }
    out
}

/// The tokens that are part of an interpolated string.
pub fn in_strings(s: &Stream) -> Vec<bool> {
    let mut inside = false;
    s.tokens()
        .iter()
        .map(|t| {
            let is_string = t.kind == Kind::String;
            inside |= is_string && t.part == Part::Head;
            let here = inside;
            inside &= !(is_string && t.part == Part::Tail);
            here
        })
        .collect()
}

/// Line breaks in v: "\n", "\r" or "\r\n".
pub fn line_breaks(v: &[u8]) -> usize {
    let pairs = v.windows(2).filter(|w| w == b"\r\n").count();
    v.iter().filter(|c| is_break(c)).count() - pairs
}

pub fn through_first_break(v: &[u8]) -> &[u8] {
    match v.iter().position(is_break) {
        Some(i) if v[i..].starts_with(b"\r\n") => &v[..i + 2],
        Some(i) => &v[..=i],
        None => v,
    }
}

pub fn after_last_break(v: &[u8]) -> &[u8] {
    &v[v.iter().rposition(is_break).map_or(0, |i| i + 1)..]
}

fn is_break(c: &u8) -> bool {
    matches!(c, b'\n' | b'\r')
}

/// The first line break of the file.
pub fn file_line_break(s: &Stream) -> &'static [u8] {
    for (i, t) in s.tokens().iter().enumerate() {
        let Some(at) = t.value.iter().position(is_break) else {
            continue;
        };
        if t.value[at] == b'\n' {
            return b"\n";
        }
        let next = t.value.get(at + 1).or_else(|| {
            let after = s.tokens().get(i + 1)?;
            after.value.first()
        });
        return if next == Some(&b'\n') { b"\r\n" } else { b"\r" };
    }
    b"\n"
}

/// The whitespace at i is one column wide, with a tab stop every 4 columns.
pub fn is_one_column(s: &Stream, i: usize) -> bool {
    let v = &s.at(i).value;
    if v != b"\t" {
        return v.len() == 1 && !is_break(&v[0]);
    }
    let mut line = Vec::new();
    for t in s.tokens()[..i].iter().rev() {
        let start = t.value.iter().rposition(|&c| c == b'\n');
        line.push(&t.value[start.map_or(0, |n| n + 1)..]);
        if start.is_some() {
            break;
        }
    }
    line.reverse();
    let mut column = 0;
    for c in String::from_utf8_lossy(&line.concat()).chars() {
        column += if c == '\t' { 4 - column % 4 } else { 1 };
    }
    column % 4 == 3
}
