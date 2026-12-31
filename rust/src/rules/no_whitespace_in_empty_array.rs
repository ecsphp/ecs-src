use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace in an empty short array: "[ ]" -> "[]".
pub struct NoWhitespaceInEmptyArray;

impl Fixer for NoWhitespaceInEmptyArray {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceInEmptyArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/NoWhitespaceInEmptyArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            if s.is_punct(Some(i), b"[")
                && s.kind(i + 1) == Kind::Whitespace
                && s.is_punct(Some(i + 2), b"]")
                && !s.is_offset_open(i)
            {
                s.remove_at(i + 1);
                changed = true;
            }
            i += 1;
        }
        changed
    }
}
