use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces "$this?->" with "$this->", as $this is never null.
pub struct NoUselessNullsafeOperator;

impl Fixer for NoUselessNullsafeOperator {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NoUselessNullsafeOperatorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NoUselessNullsafeOperatorFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_punct(Some(i), b"?->")
                && s.prev_non_whitespace(i).is_some_and(|p| {
                    s.kind(p) == Kind::Variable && s.at(p).value.eq_ignore_ascii_case(b"$this")
                })
            {
                s.set_value(i, b"->");
                changed = true;
            }
        }
        changed
    }
}
