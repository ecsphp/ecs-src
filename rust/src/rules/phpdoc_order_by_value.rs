use crate::docblock::{DocLine, edit_docblocks};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::trim_space;

/// Sorts the annotations of the configured tags ("covers" by default) that
/// follow each other by their value.
#[derive(Clone)]
pub struct PhpdocOrderByValue {
    pub annotations: Vec<String>,
}

impl Default for PhpdocOrderByValue {
    fn default() -> Self {
        PhpdocOrderByValue {
            annotations: vec!["covers".to_owned()],
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(list) = options.get("annotations").and_then(Value::as_array) {
            f.annotations = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for annotation in &self.annotations {
                let key = |line: &DocLine| comparable(line, annotation.as_bytes());
                for run in doc
                    .lines
                    .chunk_by_mut(|a, b| key(a).is_some() && key(b).is_some())
                {
                    if !run.is_sorted_by_key(key) {
                        run.sort_by_cached_key(key);
                        changed = true;
                    }
                }
            }
            changed
        })
    }
}

/// What a line of the annotation is sorted by, in lower case.
fn comparable(line: &DocLine, annotation: &[u8]) -> Option<Vec<u8>> {
    let text = trim_space(&line.content).to_ascii_lowercase();
    let annotation = annotation.to_ascii_lowercase();
    let value = text.strip_prefix(b"@")?.strip_prefix(&annotation[..])?;
    if !matches!(value.first(), Some(b' ' | b'\t')) {
        return None;
    }
    let mut rest = trim_space(value);
    if rest.is_empty() {
        return None;
    }
    match &annotation[..] {
        b"property" | b"property-read" | b"property-write" => {
            if let Some(i) = rest.iter().position(|&c| c == b'$') {
                rest = &rest[i + 1..];
            }
            if let Some(j) = rest.iter().position(|&c| c == b' ' || c == b'\t') {
                rest = &rest[..j];
            }
        }
        b"method" => {
            if let Some(i) = rest.iter().position(|&c| c == b'(') {
                rest = &rest[..i];
            }
            if let Some(last) = rest
                .split(|c| c.is_ascii_whitespace())
                .rfind(|field| !field.is_empty())
            {
                rest = last;
            }
        }
        _ => {}
    }
    Some(rest.to_vec())
}
