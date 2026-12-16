use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Splits a group of attributes: "#[A, B]" -> "#[A] #[B]".
pub struct DisallowAttributesJoining;

impl Fixer for DisallowAttributesJoining {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Attributes\DisallowAttributesJoiningSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Attributes/DisallowAttributesJoiningSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for open in (0..s.len()).rev() {
            if s.kind(open) == Kind::AttributeStart
                && let Some(close) = s.attribute_end(open)
            {
                for (comma, next) in separators(s, open, close).into_iter().rev() {
                    s.insert_at(next, Token::new(Kind::AttributeStart, b"#["));
                    s.remove_at(comma);
                    let last = s.prev_meaningful(comma).unwrap_or(open);
                    s.insert_at(last + 1, Token::new(Kind::AttributeEnd, b"]"));
                    changed = true;
                }
            }
        }
        changed
    }
}

/// The commas between two attributes, each with the start of the second.
fn separators(s: &Stream, open: usize, close: usize) -> Vec<(usize, usize)> {
    let mut commas = Vec::new();
    let mut i = open + 1;
    while i < close {
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).unwrap_or(close);
        } else if s.is_punct(Some(i), b",")
            && let Some(next) = s.next_meaningful(i).filter(|&next| next < close)
        {
            commas.push((i, next));
        }
        i += 1;
    }
    commas
}
