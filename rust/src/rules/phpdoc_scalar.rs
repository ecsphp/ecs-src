use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpdoc_types::rename_types;
use crate::stream::Stream;

/// Uses the short scalar types in phpdoc: "@param integer" -> "@param int".
pub struct PhpdocScalar;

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

    fn fix(&self, s: &mut Stream) -> bool {
        // case-sensitive, as a class can be named "Str"
        rename_types(s, |name| {
            let short: &[u8] = match name {
                b"boolean" => b"bool",
                b"callback" => b"callable",
                b"double" | b"real" => b"float",
                b"integer" => b"int",
                b"str" => b"string",
                _ => return None,
            };
            Some(short.to_vec())
        })
    }
}
