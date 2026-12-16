use super::constant_spacing::space_statements;
use crate::class_statements::StatementKind;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Leaves at most one blank line after a property, and one before the next member with a comment or an attribute.
pub struct PropertySpacing;

impl Fixer for PropertySpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/PropertySpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        space_statements(s, StatementKind::Property)
    }
}
