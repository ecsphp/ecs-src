use super::modifier_keywords::{ModifierKeywords, fix_with};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::with_options::with_options;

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

    /// "elements": the members to fix, of "const", "property" and "method".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let elements = config.get("elements").and_then(Value::as_strings);
        let options = elements.map_or([true; 3], |e| {
            ["const", "property", "method"].map(|kind| e.contains(&kind))
        });
        with_options(VisibilityRequired, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        ModifierKeywords.fix(s)
    }
}
