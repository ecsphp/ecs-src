//! The native types in the signature of a function, as Slevomat reads them.

use crate::stream::Stream;
use crate::token::Kind;

pub struct Parameter {
    /// The token of the variable.
    pub variable: usize,
    /// The type without whitespace.
    pub hint: Option<Vec<u8>>,
}

/// The "(" after the function, closure or arrow function at i, and its ")".
pub fn parentheses(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = s.next_meaningful(next?);
    }
    if s.is_keyword(Some(i), b"function") && matches!(s.kind(next?), Kind::Ident | Kind::Keyword) {
        next = s.next_meaningful(next?);
    }
    let open = next.filter(|_| s.is_punct(next, b"("))?;
    Some((open, s.match_forward(open)?))
}

pub fn is_closure(s: &Stream, function: usize) -> bool {
    let mut next = s.next_meaningful(function);
    if s.is_punct(next, b"&") {
        next = next.and_then(|reference| s.next_meaningful(reference));
    }
    s.is_punct(next, b"(")
}

/// All variables between the parentheses.
pub fn parameters(s: &Stream, function: usize) -> Vec<Parameter> {
    let Some((open, close)) = parentheses(s, function) else {
        return Vec::new();
    };
    let variables = (open..close).filter(|&i| s.kind(i) == Kind::Variable && s.at(i).value != b"$");
    variables
        .map(|variable| Parameter {
            variable,
            hint: hint_before(s, variable),
        })
        .collect()
}

fn hint_before(s: &Stream, variable: usize) -> Option<Vec<u8>> {
    let mut end = variable.checked_sub(1)?;
    while s.at(end).is_trivia() || s.is_any_punct(Some(end), &[b"&", b"..."]) {
        end = end.checked_sub(1)?;
    }
    let mut depth = 0;
    let mut start = end + 1;
    while let Some(i) = start.checked_sub(1) {
        let is_part = match s.kind(i) {
            Kind::Whitespace | Kind::Ident => true,
            Kind::Keyword => is_type_keyword(s, i),
            Kind::Punct => match s.at(i).value.as_slice() {
                b"\\" | b"|" | b"&" | b"?" => true,
                b")" => {
                    depth += 1;
                    true
                }
                b"(" => {
                    depth -= 1;
                    depth >= 0
                }
                _ => false,
            },
            _ => false,
        };
        if !is_part {
            break;
        }
        start = i;
    }
    let hint = without_space(s, start, end + 1);
    (!hint.is_empty()).then_some(hint)
}

/// The other types are names for the lexer.
pub fn is_type_keyword(s: &Stream, i: usize) -> bool {
    s.is_any_keyword(Some(i), &[b"array", b"callable"])
}

/// The return type without whitespace.
pub fn return_hint(s: &Stream, function: usize) -> Option<Vec<u8>> {
    let (_, close) = parentheses(s, function)?;
    let mut colon = s.next_meaningful(close);
    if s.is_keyword(colon, b"use") {
        let open = s.next_meaningful(colon?)?;
        colon = s.next_meaningful(s.match_forward(open)?);
    }
    let colon = colon.filter(|_| s.is_punct(colon, b":"))?;
    let ends: &[&[u8]] = match s.is_keyword(Some(function), b"fn") {
        true => &[b"=>"],
        false => &[b"{", b";"],
    };
    let end = s.next_punct(colon, ends)?;
    let last = s.prev_meaningful(end)?;
    let first = s.next_meaningful(colon).filter(|&first| first <= last)?;
    Some(without_space(s, first, last + 1))
}

fn without_space(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    let tokens = s.tokens()[start..end].iter();
    let parts: Vec<&[u8]> = tokens
        .filter(|t| t.kind != Kind::Whitespace)
        .map(|t| t.value.as_slice())
        .collect();
    parts.concat()
}
