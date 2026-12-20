use super::slevomat_disallow_trailing_comma_in_call::remove_commas;
use super::slevomat_require_trailing_comma_in_declaration::parameter_list;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Removes the comma after the last parameter.
pub struct DisallowTrailingCommaInDeclaration;

impl Fixer for DisallowTrailingCommaInDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/DisallowTrailingCommaInDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let ends = code_tokens(s)
            .into_iter()
            .filter_map(|i| parameter_list(s, i))
            .filter_map(|(_, close)| Some((s.prev_non_whitespace(close)?, close)))
            .collect();
        remove_commas(s, ends)
    }
}
