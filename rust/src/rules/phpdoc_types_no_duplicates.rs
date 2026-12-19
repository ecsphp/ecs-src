use super::phpdoc_array_type::edit_tag_types;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::type_expression::unique_types;

/// Removes a type that a union or intersection has twice: "int|string|int" -> "int|string".
pub struct PhpdocTypesNoDuplicates;

impl Fixer for PhpdocTypesNoDuplicates {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesNoDuplicatesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypesNoDuplicatesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tag_types(s, unique_types)
    }
}
