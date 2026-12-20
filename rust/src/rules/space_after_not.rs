use super::space_after_cast_sniff::put_space_after;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Puts one space after "!": "!$a" to "! $a".
pub struct SpaceAfterNot;

impl Fixer for SpaceAfterNot {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/SpaceAfterNotSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"!") {
                changed |= put_space_after(s, i);
            }
            i += 1;
        }
        changed
    }
}
