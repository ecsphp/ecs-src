use super::slevomat_type_hints_shared::annotation_pointers;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::DocPart;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::slevomat_phpdoc::{Docs, doc_closer, is_doc_open};
use crate::stream::Stream;

/// Removes the configured annotations from doc comments; none by default.
#[derive(Clone, Default)]
pub struct ForbiddenAnnotations {
    forbidden: Vec<String>,
}

impl Fixer for ForbiddenAnnotations {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\ForbiddenAnnotationsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/ForbiddenAnnotationsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(list) = string_list(options.get("forbiddenAnnotations")) {
            configured.forbidden = list;
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.forbidden.is_empty() {
            return false;
        }
        fix_file(s, |f| {
            let d = Docs::new(f);
            for open in 0..f.len() {
                if is_doc_open(f, open) {
                    self.process(f, &d, open);
                }
            }
        })
    }
}

/// The trimmed, non-empty strings of a list option, None when it is no list.
pub(super) fn string_list(v: Option<&Value>) -> Option<Vec<String>> {
    let items = v?.as_array()?;
    Some(
        items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// The PHP trim() characters.
pub(super) fn php_trim(v: &[u8]) -> &[u8] {
    let is_trim = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0b');
    let start = v.iter().position(|c| !is_trim(c)).unwrap_or(v.len());
    let end = v.iter().rposition(|c| !is_trim(c)).map_or(start, |i| i + 1);
    &v[start..end]
}

fn is_part(f: &PhpcsFixer, i: usize, part: DocPart) -> bool {
    f.doc(i) == Some(part)
}

impl ForbiddenAnnotations {
    fn process(&self, f: &PhpcsFixer, d: &Docs, open: usize) {
        let Some(p) = d.parse(open) else {
            return;
        };
        let closer = doc_closer(f, open);
        for a in &p.annotations {
            if !self.forbidden.contains(&a.name) {
                continue;
            }
            let (ann_start, ann_end) = annotation_pointers(f, &p, a.node);
            // pointers past the doc comment remove other code; blink panics on
            // the last of them
            if ann_start > closer {
                continue;
            }

            let star = (open..ann_start)
                .rev()
                .find(|&j| is_part(f, j, DocPart::Star));
            let mut start = star.unwrap_or(ann_start);

            let Some(mut next) = (ann_end + 1..f.len())
                .find(|&j| is_part(f, j, DocPart::Tag) || is_part(f, j, DocPart::Close))
            else {
                continue;
            };
            if is_part(f, next, DocPart::Tag)
                && let Some(j) = (0..next).rev().find(|&j| is_part(f, j, DocPart::Star))
            {
                next = j;
            }
            let end = next as isize - 1;

            if is_part(f, next, DocPart::Close) && star.is_some() {
                let mut before = start as isize - 1;
                while before >= 0
                    && (is_part(f, before as usize, DocPart::Space)
                        || is_part(f, before as usize, DocPart::Star))
                {
                    before -= 1;
                }
                if let Some(j) =
                    ((before + 1) as usize..f.len()).find(|&j| is_part(f, j, DocPart::Star))
                {
                    start = j;
                }
            }

            f.changeset(|| {
                let mut j = start as isize;
                while j <= end {
                    f.clear(j as usize);
                    j += 1;
                }
                let useful = (open + 1..closer).any(|j| {
                    let text = f.text(j);
                    let c = php_trim(&text);
                    !c.is_empty() && c != b"*"
                });
                if !useful {
                    // a missing next effective token removes nothing, like -1 in blink
                    if let Some(after) = f.next_effective(closer + 1) {
                        (open..after).for_each(|j| f.clear(j));
                    }
                }
            });
        }
    }
}
