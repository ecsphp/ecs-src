//! The statements in the bodies of classes, interfaces, traits and enums, with
//! the lines they are on.

use crate::class_like::body_open;
use crate::stream::Stream;
use crate::token::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementKind {
    TraitUse,
    Const,
    EnumCase,
    Method,
    Property,
}

pub struct ClassStatement {
    pub kind: StatementKind,
    /// The first token after the attributes
    pub start: usize,
    /// The "use", "const", "case" or "function", or the first variable
    pub key: usize,
    /// The ";" or "}"
    pub end: usize,
}

/// The statements of each body, in source order.
pub fn class_statements(s: &Stream) -> Vec<Vec<ClassStatement>> {
    (0..s.len())
        .filter(|&i| s.is_class_like(i))
        .filter_map(|i| body_open(s, i))
        .filter_map(|open| Some(body_statements(s, open, s.match_forward(open)?)))
        .collect()
}

fn body_statements(s: &Stream, open: usize, close: usize) -> Vec<ClassStatement> {
    let mut out = Vec::new();
    let mut i = open + 1;
    while i < close {
        if let Some(end) = s.attribute_end(i) {
            i = end + 1;
        } else if s.at(i).is_trivia() {
            i += 1;
        } else {
            let (statement, end) = statement(s, i, close);
            out.extend(statement);
            i = end + 1;
        }
    }
    out
}

/// The statement from start, None for one of another kind, and its last token.
fn statement(s: &Stream, start: usize, close: usize) -> (Option<ClassStatement>, usize) {
    let mut found = None;
    let mut holds_scope = false;
    let mut i = start;
    while i < close {
        let t = s.at(i);
        match t.kind {
            Kind::Punct => match t.value.as_slice() {
                b"(" | b"[" => i = s.match_forward(i).unwrap_or(i),
                b"{" if holds_scope => {
                    i = s.match_forward(i).unwrap_or(i);
                    holds_scope = false;
                }
                b"{" => {
                    i = s.match_forward(i).unwrap_or(i);
                    break;
                }
                b";" => break,
                _ => {}
            },
            _ if found.is_some() => {
                // the body of a closure in a default value
                holds_scope |= s.is_keyword(Some(i), b"function")
                    && found.is_some_and(|(kind, _)| kind != StatementKind::Method);
            }
            // "$a = 1;" is no property
            Kind::Variable if !is_member_modifier(s, start) => {}
            _ => found = statement_kind(s, i).map(|kind| (kind, i)),
        }
        i += 1;
    }
    let statement = found
        .filter(|_| i < close)
        .map(|(kind, key)| ClassStatement {
            kind,
            start,
            key,
            end: i,
        });
    (statement, i)
}

fn statement_kind(s: &Stream, i: usize) -> Option<StatementKind> {
    let t = s.at(i);
    if t.kind == Kind::Variable {
        return Some(StatementKind::Property);
    }
    if t.kind != Kind::Keyword {
        return None;
    }
    match t.value.to_ascii_lowercase().as_slice() {
        b"use" => Some(StatementKind::TraitUse),
        b"const" => Some(StatementKind::Const),
        b"case" => Some(StatementKind::EnumCase),
        b"function" => Some(StatementKind::Method),
        _ => None,
    }
}

pub fn is_member_modifier(s: &Stream, i: usize) -> bool {
    s.is_property_modifier(i) || s.is_any_keyword(Some(i), &[b"final", b"abstract"])
}

/// The "function" at i starts a closure.
pub fn is_closure(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = next.and_then(|n| s.next_meaningful(n));
    }
    s.is_keyword(Some(i), b"function") && s.is_punct(next, b"(")
}

/// Number of line breaks in the tokens from start up to end.
pub fn line_breaks(s: &Stream, start: usize, end: usize) -> usize {
    s.tokens()[start..end]
        .iter()
        .map(|t| t.value.iter().filter(|&&c| c == b'\n').count())
        .sum()
}

/// What is before the token at i on its line.
pub fn line_before(s: &Stream, i: usize) -> Vec<u8> {
    let mut start = i;
    let mut line = Vec::new();
    while start > 0 {
        start -= 1;
        let v = &s.at(start).value;
        if let Some(at) = v.iter().rposition(|&c| c == b'\n') {
            line.extend_from_slice(&v[at + 1..]);
            start += 1;
            break;
        }
    }
    for t in &s.tokens()[start..i] {
        line.extend_from_slice(&t.value);
    }
    line
}
