use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;

/// Normalizes self references of a return tag: "@return this" -> "@return $this".
/// The replacements map a lower-cased alias to its type.
#[derive(Clone)]
pub struct PhpdocReturnSelfReference {
    pub replacements: Vec<(String, String)>,
}

impl Default for PhpdocReturnSelfReference {
    fn default() -> Self {
        let replacements = [
            ("this", "$this"),
            ("@this", "$this"),
            ("$self", "self"),
            ("@self", "self"),
            ("$static", "static"),
            ("@static", "static"),
        ];
        PhpdocReturnSelfReference {
            replacements: replacements
                .iter()
                .map(|(from, to)| (from.to_string(), to.to_string()))
                .collect(),
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(Value::Object(entries)) = options.get("replacements") {
            f.replacements = entries
                .iter()
                .filter_map(|(from, to)| Some((from.to_lowercase(), to.as_str()?.to_owned())))
                .collect();
        }
        Some(Box::new(f))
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
                    .map(|ty| self.replacement(ty).unwrap_or(ty))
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

impl PhpdocReturnSelfReference {
    fn replacement(&self, ty: &[u8]) -> Option<&[u8]> {
        let ty = String::from_utf8_lossy(ty).to_lowercase();
        self.replacements
            .iter()
            .rfind(|(from, _)| *from == ty)
            .map(|(_, to)| to.as_bytes())
    }
}
