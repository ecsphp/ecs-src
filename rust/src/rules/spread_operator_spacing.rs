use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Removes the space after "...": "... $a" -> "...$a".
pub struct SpreadOperatorSpacing;

impl Fixer for SpreadOperatorSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Operators/SpreadOperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.is_punct(Some(i), b"...")
                && s.next_non_whitespace(i).is_some_and(|next| next > i + 1)
            {
                s.clear(i + 1);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
