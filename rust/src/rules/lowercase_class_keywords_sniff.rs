use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::lowercase_keywords;
use crate::stream::Stream;

/// Lowercases the keywords that declare classes and constants: "Final Class" to "final class".
pub struct LowercaseClassKeywordsSniff;

impl Fixer for LowercaseClassKeywordsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\LowercaseClassKeywordsSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Classes/LowercaseClassKeywordsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        lowercase_keywords(
            s,
            &[
                &b"class"[..],
                b"interface",
                b"trait",
                b"enum",
                b"extends",
                b"implements",
                b"abstract",
                b"final",
                b"readonly",
                b"var",
                b"const",
            ],
        )
    }
}
