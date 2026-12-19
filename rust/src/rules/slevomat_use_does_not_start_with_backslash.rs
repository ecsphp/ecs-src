use super::no_leading_import_slash::remove_import_slashes;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Removes the leading backslash of an import: "use \Foo;" -> "use Foo;".
pub struct UseDoesNotStartWithBackslash;

impl Fixer for UseDoesNotStartWithBackslash {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\UseDoesNotStartWithBackslashSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/UseDoesNotStartWithBackslashSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_import_slashes(s)
    }
}
