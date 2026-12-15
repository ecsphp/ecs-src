use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpdoc_types::rename_types;
use crate::stream::Stream;

/// Lowercases native types in phpdoc: "@param String" -> "@param string".
pub struct PhpdocTypes;

impl Fixer for PhpdocTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn fix(&self, s: &mut Stream) -> bool {
        rename_types(s, |name| {
            let lower = name.to_ascii_lowercase();
            TYPES
                .iter()
                .any(|ty| ty.as_bytes() == lower)
                .then_some(lower)
        })
    }
}

#[rustfmt::skip]
const TYPES: &[&str] = &[
    "boolean", "double", "integer",
    "$this", "false", "mixed", "parent", "resource", "scalar", "self", "static", "true", "void",
    "array", "bool", "callable", "float", "int", "iterable", "null", "object", "string",
];
