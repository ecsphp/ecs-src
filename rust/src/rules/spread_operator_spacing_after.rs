use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space after the spread operator: "... $a" to "...$a".
pub struct SpreadOperatorSpacingAfter;

impl Fixer for SpreadOperatorSpacingAfter {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/SpreadOperatorSpacingAfterSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            // a comment and the "..." of "foo(... )" stay as they are
            if s.is_punct(Some(i), b"...")
                && s.kind(i + 1) == Kind::Whitespace
                && !s.at(i + 2).is_trivia()
                && !s.is_punct(Some(i + 2), b")")
            {
                s.remove_at(i + 1);
                changed = true;
            }
            i += 1;
        }
        changed
    }
}
