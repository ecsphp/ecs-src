use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;

/// Normalizes self references of a return tag: "@return this" -> "@return $this".
pub struct PhpdocReturnSelfReference;

impl Fixer for PhpdocReturnSelfReference {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocReturnSelfReferenceFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in &mut doc.lines {
                let Some(start) = line
                    .tag()
                    .filter(|(tag, _)| tag.eq_ignore_ascii_case(b"@return"))
                    .map(|(_, start)| start)
                else {
                    continue;
                };
                let end = start
                    + line.content[start..]
                        .iter()
                        .take_while(|&&c| !is_space(c))
                        .count();
                let types: Vec<&[u8]> = line.content[start..end]
                    .split(|&c| c == b'|')
                    .map(|ty| replacement(ty).unwrap_or(ty))
                    .collect();
                let types = types.join(&b'|');
                if types != line.content[start..end] {
                    line.content.splice(start..end, types);
                    changed = true;
                }
            }
            changed
        })
    }
}

fn replacement(ty: &[u8]) -> Option<&'static [u8]> {
    match ty.to_ascii_lowercase().as_slice() {
        b"this" | b"@this" => Some(b"$this"),
        b"$self" | b"@self" => Some(b"self"),
        b"$static" | b"@static" => Some(b"static"),
        _ => None,
    }
}
