use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_types::rename_types;
use crate::stream::Stream;

/// Uses the short scalar types in phpdoc: "@param integer" -> "@param int".
/// The types are the aliases it replaces.
#[derive(Clone)]
pub struct PhpdocScalar {
    pub types: Vec<String>,
}

impl Default for PhpdocScalar {
    fn default() -> Self {
        let types = ["boolean", "callback", "double", "integer", "real", "str"];
        PhpdocScalar {
            types: types.iter().map(|ty| ty.to_string()).collect(),
        }
    }
}

impl Fixer for PhpdocScalar {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocScalarFixer.php")
    }

    fn priority(&self) -> i32 {
        15
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(list) = options.get("types").and_then(Value::as_array) {
            f.types = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // case-sensitive, as a class can be named "Str"
        rename_types(s, |name| {
            let short: &[u8] = match name {
                b"boolean" => b"bool",
                b"callback" => b"callable",
                b"double" | b"real" => b"float",
                b"integer" => b"int",
                b"str" => b"string",
                b"never-return" | b"never-returns" | b"no-return" => b"never",
                _ => return None,
            };
            self.types
                .iter()
                .any(|ty| ty.as_bytes() == name)
                .then(|| short.to_vec())
        })
    }
}
