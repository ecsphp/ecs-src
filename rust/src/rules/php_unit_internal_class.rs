use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{annotate_class, has_modifier, test_classes};
use crate::stream::Stream;

/// Marks test classes that are not abstract as "@internal".
pub struct PhpUnitInternalClass;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            let is_anonymous = s.is_keyword(s.prev_meaningful(class), b"new");
            let is_abstract = has_modifier(s, class, b"abstract");
            if !is_anonymous && !is_abstract {
                changed |= annotate_class(s, class, b"internal", &[b"internal"], &[]);
            }
        }
        changed
    }
}
