use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{annotate_class, has_modifier, test_classes};
use crate::stream::Stream;

/// Marks test classes that are not abstract as "@internal".
#[derive(Clone, Default)]
pub struct PhpUnitInternalClass {
    /// Of "normal", "final" and "abstract"; None for the first two
    pub types: Option<Vec<String>>,
}

impl Fixer for PhpUnitInternalClass {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitInternalClassFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitInternalClassFixer.php")
    }

    fn priority(&self) -> i32 {
        68
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(types) = options.get("types").and_then(Value::as_strings) {
            f.types = Some(types.into_iter().map(str::to_string).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let has_type = |name: &str| match &self.types {
            Some(types) => types.iter().any(|t| t == name),
            None => name != "abstract",
        };
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            let is_anonymous = s.is_keyword(s.prev_meaningful(class), b"new");
            let is_allowed = if has_modifier(s, class, b"final") {
                has_type("final")
            } else if has_modifier(s, class, b"abstract") {
                has_type("abstract")
            } else {
                has_type("normal")
            };
            if !is_anonymous && is_allowed {
                changed |= annotate_class(s, class, b"internal", &[b"internal"], &[]);
            }
        }
        changed
    }
}
