use super::constant_spacing::space_statements;
use crate::class_statements::StatementKind;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Leaves at most one blank line between enum cases, and puts one before a case with a comment or an attribute.
pub struct EnumCaseSpacing;

impl Fixer for EnumCaseSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/EnumCaseSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        space_statements(s, StatementKind::EnumCase)
    }
}
