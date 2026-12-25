use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Fixes the casing of the tags, "@inheritDoc" by default.
#[derive(Clone)]
pub struct PhpdocTagCasing {
    pub tags: Vec<String>,
}

impl Default for PhpdocTagCasing {
    fn default() -> Self {
        PhpdocTagCasing {
            tags: vec!["inheritDoc".to_owned()],
        }
    }
}

impl Fixer for PhpdocTagCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        11
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(list) = options.get("tags").and_then(Value::as_array) {
            f.tags = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in &mut doc.lines {
                for tag in &self.tags {
                    changed |= fix_tag(&mut line.content, tag.as_bytes());
                }
            }
            changed
        })
    }
}

/// Rewrites each "@tag" that ends at a word boundary, whatever its case.
fn fix_tag(v: &mut [u8], tag: &[u8]) -> bool {
    let is_word = |c: Option<&u8>| c.is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric());
    let mut changed = false;
    let mut i = 0;
    while i < v.len() {
        let end = i + 1 + tag.len();
        if v[i] != b'@'
            || end > v.len()
            || !v[i + 1..end].eq_ignore_ascii_case(tag)
            || is_word(v.get(end - 1)) == is_word(v.get(end))
        {
            i += 1;
            continue;
        }
        if v[i + 1..end] != *tag {
            v[i + 1..end].copy_from_slice(tag);
            changed = true;
        }
        i = end;
    }
    changed
}
