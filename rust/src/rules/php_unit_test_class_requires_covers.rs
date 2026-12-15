use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{annotate_class, has_modifier, test_classes};
use crate::stream::Stream;

/// Adds "@coversNothing" to test classes that do not say what they cover.
pub struct PhpUnitTestClassRequiresCovers;

impl Fixer for PhpUnitTestClassRequiresCovers {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestClassRequiresCoversFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitTestClassRequiresCoversFixer.php")
    }

    fn priority(&self) -> i32 {
        9
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            if !s.is_anonymous_class(class) && !has_modifier(s, class, b"abstract") {
                changed |= annotate_class(
                    s,
                    class,
                    b"coversNothing",
                    &[b"covers", b"coversDefaultClass", b"coversNothing"],
                    &[
                        b"CoversClass",
                        b"CoversNothing",
                        b"CoversMethod",
                        b"CoversFunction",
                        b"CoversTrait",
                    ],
                );
            }
        }
        changed
    }
}
