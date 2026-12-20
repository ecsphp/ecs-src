use super::slevomat_require_yoda_comparison::{CALL, dynamism, swap_comparisons};
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// "1 === $a" -> "$a === 1", for anything that is more constant than the right side.
pub struct DisallowYodaComparison;

impl Fixer for DisallowYodaComparison {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowYodaComparisonSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/DisallowYodaComparisonSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        swap_comparisons(s, |s, left, right| {
            // "1 === $a = foo()" needs the variable on the right
            let is_assigned = s
                .next_meaningful(right.1)
                .is_some_and(|next| is_assignment(s.at(next)));
            !is_assigned
                && matches!((dynamism(s, left), dynamism(s, right)), (Some(l), Some(r))
                    if l < r && l < CALL)
        })
    }
}
