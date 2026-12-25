use crate::docblock::remove_doc_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes "@package" and "@subpackage" tags.
pub struct PhpdocNoPackage;

impl Fixer for PhpdocNoPackage {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoPackageFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoPackageFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_doc_lines(s, |line| {
            line.has_tag(b"@package") || line.has_tag(b"@subpackage")
        })
    }
}
