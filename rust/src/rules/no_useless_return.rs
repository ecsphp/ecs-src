use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes a bare "return;" at the end of a function, method or closure body.
pub struct NoUselessReturn;

impl Fixer for NoUselessReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ReturnNotation\NoUselessReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ReturnNotation/NoUselessReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        -18
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"return")
                && !s.is_member_name(i)
                && let Some(semicolon) = s
                    .next_non_whitespace(i)
                    .filter(|&n| s.is_punct(Some(n), b";"))
                && let Some(close) = s
                    .next_non_whitespace(semicolon)
                    .filter(|&n| s.is_punct(Some(n), b"}"))
                && s.match_backward(close)
                    .is_some_and(|open| s.is_keyword(s.brace_owner(open), b"function"))
            {
                s.replace_range(i, semicolon, Vec::new());
                changed = true;
                continue;
            }
            i += 1;
        }
        changed
    }
}
