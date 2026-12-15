use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Fixes the casing of "@inheritDoc".
pub struct PhpdocTagCasing;

impl Fixer for PhpdocTagCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in &mut doc.lines {
                changed |= fix_tag(&mut line.content);
            }
            changed
        })
    }
}

const TAG: &[u8] = b"@inheritDoc";

fn fix_tag(v: &mut [u8]) -> bool {
    let mut changed = false;
    for i in 0..v.len() {
        let end = i + TAG.len();
        if v[i] != b'@'
            || v.get(end)
                .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric())
        {
            continue;
        }
        if let Some(tag) = v.get_mut(i..end)
            && tag != TAG
            && tag.eq_ignore_ascii_case(TAG)
        {
            tag.copy_from_slice(TAG);
            changed = true;
        }
    }
    changed
}
