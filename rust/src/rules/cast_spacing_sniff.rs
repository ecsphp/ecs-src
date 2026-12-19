use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::cast_close;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the spaces in a cast: "( int )" -> "(int)".
pub struct CastSpacingSniff;

impl Fixer for CastSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\CastSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/CastSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.phpcs_cast_type_at(i).is_some()
                && let Some(close) = cast_close(s, i)
            {
                for j in (i + 1..close).rev() {
                    if s.kind(j) == Kind::Whitespace {
                        s.remove_at(j);
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed
    }
}
