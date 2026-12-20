use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace around "->", "?->" and "::", line breaks included.
pub struct ObjectOperatorSpacingSniff;

impl Fixer for ObjectOperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ObjectOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/ObjectOperatorSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_punct(Some(i), &[b"->", b"?->", b"::"]) {
                if i > 0 && s.is_phpcs_space(i - 1) {
                    i -= usize::from(s.drop_phpcs_space(i - 1));
                    changed = true;
                }
                if i + 2 < s.len() && s.kind(i + 1) == Kind::Whitespace {
                    s.remove_at(i + 1);
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}
