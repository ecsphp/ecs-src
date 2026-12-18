use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space around the concatenation ".".
pub struct ConcatSpace;

impl Fixer for ConcatSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\ConcatSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/ConcatSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_punct(Some(i), b".") {
                continue;
            }
            // "1 . 2" without the space is a float
            let needs_space = |operand: Option<usize>| {
                operand.is_some_and(|o| s.at(o).is_comment() || s.kind(o) == Kind::Number)
            };
            let after = s.is_inline_space(i + 1) && !needs_space(s.next_non_whitespace(i));
            let before =
                i > 0 && s.is_inline_space(i - 1) && !needs_space(s.prev_non_whitespace(i));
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
