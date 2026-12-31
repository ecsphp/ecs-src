//! The operators that PHP_CodeSniffer wants whitespace around.

use std::collections::HashSet;

use crate::phpcs::cast_close;
use crate::rules::{is_binary_operator, is_nullable_type};
use crate::signatures::parentheses;
use crate::statements::braces;
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::Kind;

/// Without those of "declare", of default values and of references. The logical
/// ones and "." only come with_logical.
pub fn operators(s: &Stream, with_logical: bool) -> Vec<usize> {
    let colons: HashSet<usize> = ternaries(s).into_iter().map(|(_, colon)| colon).collect();
    let mut parameters = HashSet::new();
    // the "=>" of arrow functions and match arms
    let mut arrows = HashSet::new();
    let mut catches = HashSet::new();
    let mut open = Vec::new();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s.is_keyword(Some(i), b"declare") {
            let close = s.next_meaningful(i).and_then(|open| s.match_forward(open));
            let Some(close) = close else {
                break;
            };
            i = close;
        } else if s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
            if let Some((open, close)) = parentheses(s, i) {
                parameters.insert(open);
                if s.is_keyword(Some(i), b"fn") {
                    arrows.extend(top_level(s, close + 1, s.len()).find(|&j| is_arrow(s, j)));
                }
            }
        } else if s.is_keyword(Some(i), b"match") {
            if let Some((open, close)) = braces(s, i) {
                arrows.extend(top_level(s, open + 1, close).filter(|&j| is_arrow(s, j)));
            }
        } else if s.is_keyword(Some(i), b"catch") {
            catches.extend(s.next_meaningful(i));
        } else if s.is_punct(Some(i), b"(") {
            open.push(i);
        } else if s.is_punct(Some(i), b")") {
            open.pop();
        }
        let is_default = open.last().is_some_and(|open| parameters.contains(open));
        let is_caught = open.last().is_some_and(|open| catches.contains(open));
        let is_operator = match s.at(i).value.as_slice() {
            b"?" => s.is_punct(Some(i), b"?") && !is_nullable_type(s, i),
            b"+" | b"-" if s.kind(i) == Kind::Punct => !is_sign(s, i),
            b"|" if is_caught => true,
            b":" => colons.contains(&i),
            b"=>" => !arrows.contains(&i) && is_binary_operator(s, i),
            b"=" => !is_default && !s.is_punct(Some(i + 1), b"&") && is_binary_operator(s, i),
            b"." | b"&&" | b"||" => with_logical && is_binary_operator(s, i),
            _ if s.is_keyword(Some(i), b"instanceof") => true,
            _ if s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]) => {
                with_logical && is_binary_operator(s, i)
            }
            _ => is_binary_operator(s, i),
        };
        if is_operator {
            out.push(i);
        }
        i += 1;
    }
    out
}

/// A sign, unless it starts a statement.
fn is_sign(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_meaningful(i) else {
        return false;
    };
    let is_cast = || {
        let open = s.match_backward(prev);
        open.is_some_and(|open| cast_close(s, open) == Some(prev))
    };
    match s.kind(prev) {
        Kind::Punct if s.is_punct(Some(prev), b")") => is_cast(),
        Kind::Punct => !s.is_any_punct(
            Some(prev),
            &[
                b"]", b"}", b";", b"@", b"!", b"~", b"++", b"--", b"$", b"->", b"::", b"...",
            ],
        ),
        Kind::Ident => {
            matches!(
                s.at(prev).value.to_ascii_lowercase().as_slice(),
                b"exit" | b"die"
            ) && !s.is_member_name(prev)
        }
        _ => s.is_any_keyword(
            Some(prev),
            &[
                b"and", b"or", b"xor", b"return", b"echo", b"print", b"yield", b"case",
            ],
        ),
    }
}

fn is_arrow(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"=>")
}

/// The tokens from start that are in no brackets of their own.
fn top_level(s: &Stream, start: usize, end: usize) -> impl Iterator<Item = usize> {
    let mut i = start;
    std::iter::from_fn(move || {
        while i < end && s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i)? + 1;
        }
        let is_inside = i < end && !s.is_any_punct(Some(i), &[b")", b"]", b"}", b";"]);
        i += 1;
        is_inside.then_some(i - 1)
    })
}
