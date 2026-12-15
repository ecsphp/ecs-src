use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Collapses consecutive blank lines of a docblock into one.
pub struct PhpdocTrimConsecutiveBlankLineSeparation;

impl Fixer for PhpdocTrimConsecutiveBlankLineSeparation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTrimConsecutiveBlankLineSeparationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTrimConsecutiveBlankLineSeparationFixer.php")
    }

    fn priority(&self) -> i32 {
        -41
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let before = doc.lines.len();
            doc.lines
                .dedup_by(|line, previous| line.is_blank() && previous.is_blank());
            doc.lines.len() != before
        })
    }
}
