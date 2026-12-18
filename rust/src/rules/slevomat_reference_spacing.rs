use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space after a reference: "& $a" -> "&$a".
pub struct ReferenceSpacing;

impl Fixer for ReferenceSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/ReferenceSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut last_open = None;
        let mut spaces = Vec::new();
        for i in code_tokens(s) {
            if s.is_punct(Some(i), b"(") && !s.is_cast_paren(i) {
                last_open = Some(i);
            } else if s.is_punct(Some(i), b"&")
                && i + 1 < s.len()
                && s.kind(i + 1) == Kind::Whitespace
                && is_reference(s, i, last_open)
            {
                spaces.push(i + 1);
            }
        }
        for &i in &spaces {
            s.clear(i);
        }
        if !spaces.is_empty() {
            relex(s);
        }
        !spaces.is_empty()
    }
}

/// last_open is the last "(" before i, closed or not.
fn is_reference(s: &Stream, i: usize, last_open: Option<usize>) -> bool {
    let prev = s.prev_meaningful(i);
    if s.is_any_keyword(prev, &[b"function", b"fn"]) {
        return true;
    }
    if let Some(open) = last_open
        && s.match_forward(open).is_some_and(|close| close > i)
        && (opens_parameters(s, open) || s.is_keyword(s.prev_meaningful(open), b"use"))
    {
        return true;
    }
    (s.is_any_punct(prev, &[b"=", b"=>", b"[", b","]) || s.is_keyword(prev, b"as"))
        && names_variable(s, i)
}

/// The "(" of the parameters of a function, closure or arrow function.
pub(super) fn opens_parameters(s: &Stream, open: usize) -> bool {
    let skip_reference = |p: Option<usize>| match p {
        Some(i) if s.is_punct(p, b"&") => s.prev_meaningful(i),
        _ => p,
    };
    let prev = skip_reference(s.prev_meaningful(open));
    if s.is_any_keyword(prev, &[b"function", b"fn"]) {
        return true;
    }
    let name = prev.filter(|&p| matches!(s.kind(p), Kind::Ident | Kind::Keyword));
    let before = skip_reference(name.and_then(|p| s.prev_meaningful(p)));
    s.is_keyword(before, b"function")
}

/// A variable or "Foo::" follows i.
fn names_variable(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    if next.is_some_and(|n| s.kind(n) == Kind::Variable) {
        return true;
    }
    while let Some(n) = next {
        let is_name = matches!(s.kind(n), Kind::Ident)
            || s.is_keyword(next, b"static")
            || s.is_punct(next, b"\\");
        if !is_name {
            return s.is_punct(next, b"::");
        }
        next = s.next_meaningful(n);
    }
    false
}
