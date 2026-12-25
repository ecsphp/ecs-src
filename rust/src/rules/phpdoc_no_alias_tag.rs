use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Renames alias tags: "@type" -> "@var", "@link" -> "@see", or as the
/// replacements option maps them.
#[derive(Clone, Default)]
pub struct PhpdocNoAliasTag {
    /// A longer tag comes before its prefix.
    pub replacements: Option<Vec<(Vec<u8>, Vec<u8>)>>,
}

impl Fixer for PhpdocNoAliasTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoAliasTagFixer.php")
    }

    fn priority(&self) -> i32 {
        11
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(Value::Object(entries)) = options.get("replacements") {
            let mut replacements: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
            for (tag, new) in entries {
                let Some(new) = new.as_str() else {
                    continue;
                };
                replacements.retain(|(other, _)| other != tag.as_bytes());
                replacements.push((tag.as_bytes().to_vec(), new.as_bytes().to_vec()));
            }
            replacements.sort_by_key(|(tag, _)| std::cmp::Reverse(tag.len()));
            f.replacements = Some(replacements);
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let replacements: Vec<(&[u8], &[u8])> = match &self.replacements {
            None => REPLACEMENTS.to_vec(),
            Some(list) => list.iter().map(|(tag, new)| (&tag[..], &new[..])).collect(),
        };
        if replacements.is_empty() {
            return false;
        }
        edit_docblocks(s, |doc| {
            let lines: Vec<&[u8]> = doc.lines.iter().map(|l| l.content.as_slice()).collect();
            let Some(renamed) = rename_tags(&lines.join(&b'\n'), &replacements) else {
                return false;
            };
            for (line, content) in doc.lines.iter_mut().zip(renamed.split(|&c| c == b'\n')) {
                line.content = content.to_vec();
            }
            true
        })
    }
}

/// A longer tag comes before its prefix.
const REPLACEMENTS: &[(&[u8], &[u8])] = &[
    (b"property-write", b"property"),
    (b"property-read", b"property"),
    (b"type", b"var"),
    (b"link", b"see"),
];

/// Leaves "{@tag", "@tag}" and all from the first to the last of a quote alone.
fn rename_tags(v: &[u8], replacements: &[(&[u8], &[u8])]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(v.len());
    let mut changed = false;
    let mut i = 0;
    while i < v.len() {
        if matches!(v[i], b'\'' | b'"') {
            let last = v.iter().rposition(|&c| c == v[i]).unwrap_or(i);
            out.extend_from_slice(&v[i..=last]);
            i = last + 1;
            continue;
        }
        if v[i] == b'@' && !v[..i].ends_with(b"{") {
            let rest = &v[i + 1..];
            let found = replacements.iter().find(|(tag, _)| rest.starts_with(tag));
            if let Some((tag, new)) = found.filter(|(tag, _)| rest.get(tag.len()) != Some(&b'}')) {
                out.push(b'@');
                out.extend_from_slice(new);
                i += 1 + tag.len();
                changed = true;
                continue;
            }
        }
        out.push(v[i]);
        i += 1;
    }
    changed.then_some(out)
}
