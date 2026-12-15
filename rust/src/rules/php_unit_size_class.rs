use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{annotate_class, has_modifier, test_classes};
use crate::stream::Stream;

/// Marks test classes without a size as "@small".
pub struct PhpUnitSizeClass;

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

    fn fix(&self, s: &mut Stream) -> bool {
        const SIZES: &[&[u8]] = &[b"small", b"medium", b"large"];
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            if !has_modifier(s, class, b"abstract") {
                changed |= annotate_class(s, class, b"small", SIZES, SIZES);
            }
        }
        changed
    }
}
