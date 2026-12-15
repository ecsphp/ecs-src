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
                || s.opens_property_hooks(i, true)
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
