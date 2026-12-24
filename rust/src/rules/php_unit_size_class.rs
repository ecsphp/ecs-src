use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{annotate_class, has_modifier, test_classes};
use crate::stream::Stream;

/// Marks test classes without a size as "@small", or as the configured group.
#[derive(Clone, Default)]
pub struct PhpUnitSizeClass {
    pub group: String,
}

impl Fixer for PhpUnitSizeClass {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitSizeClassFixer.php")
    }

    fn priority(&self) -> i32 {
        9
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(group) = options.get("group").and_then(Value::as_str) {
            f.group = group.to_owned();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const SIZES: &[&[u8]] = &[b"small", b"medium", b"large"];
        let group = if self.group.is_empty() {
            "small"
        } else {
            &self.group
        };
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            if !has_modifier(s, class, b"abstract") {
                changed |= annotate_class(s, class, group.as_bytes(), SIZES, SIZES);
            }
        }
        changed
    }
}
