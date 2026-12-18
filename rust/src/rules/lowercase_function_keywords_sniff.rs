use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::lowercase_keywords;
use crate::stream::Stream;

/// Lowercases the keywords that declare functions: "Public Function" to "public function".
pub struct LowercaseFunctionKeywordsSniff;

impl Fixer for LowercaseFunctionKeywordsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\LowercaseFunctionKeywordsSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Functions/LowercaseFunctionKeywordsSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        lowercase_keywords(
            s,
            &[
                &b"private"[..],
                b"public",
                b"protected",
                b"abstract",
                b"static",
                b"final",
                b"function",
                b"fn",
            ],
        )
    }
}
