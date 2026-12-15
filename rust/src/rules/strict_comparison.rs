use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Compares strictly: "==" -> "===".
pub struct StrictComparison;

impl Fixer for StrictComparison {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Strict\StrictComparisonFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Strict/StrictComparisonFixer.php")
    }

    fn priority(&self) -> i32 {
        38
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_punct(Some(i), b"==") {
                s.set_value(i, b"===");
                changed = true;
            } else if s.is_any_punct(Some(i), &[b"!=", b"<>"]) {
                s.set_value(i, b"!==");
                changed = true;
            }
        }
        changed
    }
}
