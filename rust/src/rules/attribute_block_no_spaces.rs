use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes the whitespace just inside an attribute: "#[ Foo ]" -> "#[Foo]".
pub struct AttributeBlockNoSpaces;

impl Fixer for AttributeBlockNoSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\AttributeNotation\AttributeBlockNoSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}AttributeNotation/AttributeBlockNoSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for start in (0..s.len()).rev() {
            let Some(end) = s.attribute_end(start) else {
                continue;
            };
            let next = s.next_meaningful(start).unwrap_or(end).min(end);
            let last = s.prev_meaningful(end).unwrap_or(start).max(start);
            // PHP-CS-Fixer keeps both spaces when a comment stands before the "]"
            if s.has_comment(last, end) {
                continue;
            }
            if last + 1 < end {
                s.remove_at(last + 1);
                changed = true;
            }
            if start + 2 == next && last > start {
                s.remove_at(start + 1);
                changed = true;
            }
        }
        changed
    }
}
