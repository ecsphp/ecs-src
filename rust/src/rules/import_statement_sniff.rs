use super::no_leading_import_slash::remove_import_slashes;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Removes the leading backslash of an import: "use \Foo;" -> "use Foo;".
pub struct ImportStatementSniff;

impl Fixer for ImportStatementSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\ImportStatementSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Files/ImportStatementSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_import_slashes(s)
    }
}
