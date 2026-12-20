use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Writes "array(1, 2)" as "[1, 2]" and keeps a comment after "array".
pub struct DisallowLongArraySyntaxSniff;

impl Fixer for DisallowLongArraySyntaxSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowLongArraySyntaxSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Arrays/DisallowLongArraySyntaxSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"array")
                && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
                && let Some(close) = s.match_forward(open)
            {
                s.set_value(close, b"]");
                s.set_value(open, b"[");
                s.remove_at(i);
                changed = true;
            }
        }
        changed
    }
}
