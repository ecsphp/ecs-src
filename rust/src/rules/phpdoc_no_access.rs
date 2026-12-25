use crate::docblock::remove_doc_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes "@access" tags.
pub struct PhpdocNoAccess;

impl Fixer for PhpdocNoAccess {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAccessFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoAccessFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_doc_lines(s, |line| line.has_tag(b"@access"))
    }
}
