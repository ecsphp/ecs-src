use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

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
        for i in (1..s.len()).rev() {
            if !s.is_any_punct(Some(i), &[b"->", b"?->"]) {
                continue;
            }
            let is_comment = |i: usize| i < s.len() && s.at(i).is_comment();
            let after = i + 1 < s.len() && s.is_inline_space(i + 1) && !is_comment(i + 2);
            let before = i > 1 && s.is_inline_space(i - 1) && !is_comment(i - 2);
            if after {
                s.remove_at(i + 1);
            }
            if before {
                s.remove_at(i - 1);
            }
            changed |= after || before;
        }
        changed
    }
}
