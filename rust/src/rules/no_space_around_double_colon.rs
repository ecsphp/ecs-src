use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace around "::".
pub struct NoSpaceAroundDoubleColon;

impl Fixer for NoSpaceAroundDoubleColon {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NoSpaceAroundDoubleColonFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NoSpaceAroundDoubleColonFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (2..s.len().saturating_sub(1)).rev() {
            if !s.is_punct(Some(i), b"::") {
                continue;
            }
            let is_comment = |j: Option<usize>| j.is_some_and(|j| s.at(j).is_comment());
            let removes_after =
                s.kind(i + 1) == Kind::Whitespace && !is_comment(s.next_non_whitespace(i));
            let removes_before =
                s.kind(i - 1) == Kind::Whitespace && !is_comment(s.prev_non_whitespace(i));
            if removes_after {
                s.remove_at(i + 1);
            }
            if removes_before {
                s.remove_at(i - 1);
            }
            changed |= removes_after || removes_before;
        }
        changed
    }
}
