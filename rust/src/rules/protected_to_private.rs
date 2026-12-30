use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Makes the protected members of final classes private, unless a parent or a
/// trait can use them.
pub struct ProtectedToPrivate;

impl Fixer for ProtectedToPrivate {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\ProtectedToPrivateFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/ProtectedToPrivateFixer.php")
    }

    fn priority(&self) -> i32 {
        66
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let is_enum = s.is_class_like(i) && s.is_keyword(Some(i), b"enum");
            if !is_enum && !(s.is_class_like(i) && is_final_class(s, i)) {
                continue;
            }
            let Some(open) = s
                .next_punct(i, &[b"{", b";"])
                .filter(|&open| s.is_punct(Some(open), b"{"))
            else {
                continue;
            };
            let has_parent = (i..open).any(|j| s.is_keyword(Some(j), b"extends"));
            if let Some(close) = s.match_forward(open).filter(|_| !has_parent) {
                changed |= fix_class(s, open, close, is_enum);
            }
        }
        changed
    }
}

fn is_final_class(s: &Stream, class: usize) -> bool {
    let mut prev = s.prev_meaningful(class);
    while s.is_any_keyword(prev, &[b"abstract", b"readonly"]) {
        prev = prev.and_then(|p| s.prev_meaningful(p));
    }
    s.is_keyword(Some(class), b"class") && s.is_keyword(prev, b"final")
}

/// A final constant can not be private.
fn is_final_constant(s: &Stream, visibility: usize) -> bool {
    let is_final = |i: Option<usize>| s.is_keyword(i, b"final");
    let next = s.next_meaningful(visibility);
    let (is_final, keyword) = if is_final(next) {
        (true, next.and_then(|next| s.next_meaningful(next)))
    } else {
        (is_final(s.prev_meaningful(visibility)), next)
    };
    is_final && s.is_keyword(keyword, b"const")
}

fn fix_class(s: &mut Stream, open: usize, close: usize, is_enum: bool) -> bool {
    let mut members = Vec::new();
    let mut i = open + 1;
    while i < close {
        if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(close);
        } else if s.is_keyword(Some(i), b"use") && !is_enum {
            return false;
        } else if s.is_any_keyword(Some(i), &[b"protected", b"protected(set)"])
            && !names_constant(s, i)
            && !is_final_constant(s, i)
        {
            members.push(i);
        }
        i += 1;
    }
    for &i in &members {
        let visibility: &[u8] = if s.at(i).value.ends_with(b")") {
            b"private(set)"
        } else {
            b"private"
        };
        s.set_value(i, visibility);
    }
    !members.is_empty()
}

/// The keyword at i is the name in "const PROTECTED" or "const int PROTECTED".
fn names_constant(s: &Stream, i: usize) -> bool {
    let mut before = s.prev_non_whitespace(i);
    while let Some(p) = before {
        if s.is_keyword(before, b"const") {
            return true;
        }
        let is_type = s.kind(p) == Kind::Ident
            || s.is_any_punct(before, &[b"?", b"\\"])
            || (s.kind(p) == Kind::Keyword && !s.is_property_modifier(p))
                && !s.is_any_keyword(before, &[b"final", b"abstract", b"var"]);
        if !is_type {
            return false;
        }
        before = s.prev_non_whitespace(p);
    }
    false
}
