use super::spread_operator_spacing::{fix_found, set_spaces_after};
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_int;
use crate::stream::Stream;
use crate::token::Kind;

/// Sets the spaces after a reference, none unless set: "& $a" -> "&$a".
#[derive(Clone, Copy, Default)]
pub struct ReferenceSpacing {
    pub spaces: usize,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let spaces = config_int(options, "spacesCountAfterReference", self.spaces as i64);
        Some(Box::new(ReferenceSpacing {
            spaces: spaces.max(0) as usize,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.spaces > 0 {
            return fix_found(
                s,
                |s| references(s, false),
                |f, i| set_spaces_after(f, i, self.spaces),
            );
        }
        let spaces = references(s, true);
        for &i in &spaces {
            s.clear(i + 1);
        }
        if !spaces.is_empty() {
            relex(s);
        }
        !spaces.is_empty()
    }
}

/// The "&" of each reference, with_space only those before whitespace.
fn references(s: &Stream, with_space: bool) -> Vec<usize> {
    let mut last_open = None;
    let mut found = Vec::new();
    for i in code_tokens(s) {
        if s.is_punct(Some(i), b"(") && !s.is_cast_paren(i) {
            last_open = Some(i);
        } else if s.is_punct(Some(i), b"&")
            && i + 1 < s.len()
            && (!with_space || s.kind(i + 1) == Kind::Whitespace)
            && is_reference(s, i, last_open)
        {
            found.push(i);
        }
    }
    found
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
