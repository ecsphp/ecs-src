use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes single-line whitespace around "->" and "?->".
pub struct ObjectOperatorWithoutWhitespace;

impl Fixer for ObjectOperatorWithoutWhitespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\ObjectOperatorWithoutWhitespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/ObjectOperatorWithoutWhitespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"->") || s.is_punct(Some(i), b"?->") {
                if i + 1 < s.len() && is_inline_space(s, i + 1) {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if i > 0 && is_inline_space(s, i - 1) {
                    s.remove_at(i - 1);
                    i -= 1;
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}

fn is_inline_space(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Whitespace && !s.at(i).has_newline()
}
