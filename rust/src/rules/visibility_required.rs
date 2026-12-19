use super::modifier_keywords::ModifierKeywords;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// The old name of ModifierKeywords.
pub struct VisibilityRequired;

impl Fixer for VisibilityRequired {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/VisibilityRequiredFixer.php")
    }

    fn priority(&self) -> i32 {
        56
    }

    fn fix(&self, s: &mut Stream) -> bool {
        ModifierKeywords.fix(s)
    }
}
