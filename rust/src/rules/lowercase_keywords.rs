use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases PHP keywords (FUNCTION -> function).
pub struct LowercaseKeywords;

impl Fixer for LowercaseKeywords {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/LowercaseKeywordsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Keyword || !t.value.iter().any(u8::is_ascii_uppercase) {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            s.set_value(i, lower);
            changed = true;
        }
        changed
    }
}
