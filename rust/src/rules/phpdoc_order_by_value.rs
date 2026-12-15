use crate::docblock::{DocLine, edit_docblocks};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;

/// Sorts "@covers" annotations that follow each other.
pub struct PhpdocOrderByValue;

impl Fixer for PhpdocOrderByValue {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocOrderByValueFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for run in doc
                .lines
                .chunk_by_mut(|a, b| covered(a).is_some() && covered(b).is_some())
            {
                if !run.is_sorted_by_key(covered) {
                    run.sort_by_cached_key(covered);
                    changed = true;
                }
            }
            changed
        })
    }
}

/// What a "@covers" line covers, in lower case.
fn covered(line: &DocLine) -> Option<Vec<u8>> {
    let text = trim_space(&line.content).to_ascii_lowercase();
    let value = text.strip_prefix(b"@covers")?;
    matches!(value.first(), Some(b' ' | b'\t')).then(|| trim_space(value).to_vec())
}
