use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes blank lines at the start and end of a docblock.
pub struct PhpdocTrim;

impl Fixer for PhpdocTrim {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTrimFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTrimFixer.php")
    }

    fn priority(&self) -> i32 {
        -5
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let (Some(first), Some(last)) = (
                doc.lines.iter().position(|line| !line.is_blank()),
                doc.lines.iter().rposition(|line| !line.is_blank()),
            ) else {
                return false;
            };
            let before = doc.lines.len();
            doc.lines.truncate(last + 1);
            if !doc.opening_has_content() {
                doc.lines.drain(..first);
            }
            doc.lines.len() != before
        })
    }
}
