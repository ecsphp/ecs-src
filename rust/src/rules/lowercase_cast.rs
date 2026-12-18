use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Lowercases the type inside a cast: "(INT)$x" -> "(int)$x".
pub struct LowercaseCast;

impl Fixer for LowercaseCast {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\LowercaseCastFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/LowercaseCastFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some(type_idx) = s.cast_type_at(i) else {
                continue;
            };
            let lower = s.at(type_idx).value.to_ascii_lowercase();
            if lower != s.at(type_idx).value {
                s.set_value(type_idx, lower);
                changed = true;
            }
        }
        changed
    }
}
