use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Converts curly-brace index access to brackets: "$a{0}" -> "$a[0]".
pub struct NormalizeIndexBrace;

impl Fixer for NormalizeIndexBrace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\NormalizeIndexBraceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/NormalizeIndexBraceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_punct(Some(i), b"{")
                || !follows_indexable(s, i)
                || is_property_hook_brace(s, i)
            {
                continue;
            }
            if let Some(close) = s.match_forward(i) {
                s.set_value(close, b"]");
                s.set_value(i, b"[");
                changed = true;
            }
        }
        changed
    }
}

/// Only a variable (not the "$" of "${...}"), a string or a "]" can be indexed.
fn follows_indexable(s: &Stream, i: usize) -> bool {
    s.prev_non_whitespace(i).is_some_and(|p| {
        let t = s.at(p);
        match t.kind {
            Kind::Variable => t.value != b"$",
            Kind::String => true,
            Kind::Punct => t.value == b"]",
            _ => false,
        }
    })
}

/// The "{" at i opens a property hook list: "{ get; final set(int $x) {...} }".
fn is_property_hook_brace(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    let name = loop {
        let Some(j) = next else {
            return false;
        };
        if s.kind(j) == Kind::AttributeStart {
            let Some(end) = s.attribute_end(j) else {
                return false;
            };
            next = s.next_meaningful(end);
        } else if s.is_keyword(next, b"final") || s.is_punct(next, b"&") {
            next = s.next_meaningful(j);
        } else {
            break j;
        }
    };
    let t = s.at(name);
    if t.kind != Kind::Ident
        || !(t.value.eq_ignore_ascii_case(b"get") || t.value.eq_ignore_ascii_case(b"set"))
    {
        return false;
    }
    let after = s.next_meaningful(name);
    if s.is_punct(after, b"(") {
        let body = after
            .and_then(|open| s.match_forward(open))
            .and_then(|close| s.next_meaningful(close));
        return s.is_punct(body, b"{") || s.is_punct(body, b"=>");
    }
    s.is_punct(after, b"{") || s.is_punct(after, b";") || s.is_punct(after, b"=>")
}
