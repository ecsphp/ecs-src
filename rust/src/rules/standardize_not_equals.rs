use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Rewrites the "<>" operator to "!=".
pub struct StandardizeNotEquals;

impl Fixer for StandardizeNotEquals {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\StandardizeNotEqualsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/StandardizeNotEqualsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_punct(Some(i), b"<>") {
                s.set_value(i, b"!=");
                changed = true;
            }
        }
        changed
    }
}
