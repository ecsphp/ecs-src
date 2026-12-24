use super::phpdoc_array_type::edit_tag_types;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::type_expression::unique_types;

/// Removes duplicates from a phpdoc union: "@param int|string|int" -> "@param int|string".
pub struct PhpdocNoDuplicateTypes;

impl Fixer for PhpdocNoDuplicateTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoDuplicateTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoDuplicateTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tag_types(s, unique_types)
    }
}
