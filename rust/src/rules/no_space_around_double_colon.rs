use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes single-line whitespace around "::".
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
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"::") {
                if s.is_inline_space(i + 1) {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if i > 0 && s.is_inline_space(i - 1) {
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
