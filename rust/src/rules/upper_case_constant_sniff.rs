use super::lower_case_constant_sniff::recase_constants;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Uppercases true, false and null, except in types.
pub struct UpperCaseConstantSniff;

impl Fixer for UpperCaseConstantSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/PHP/UpperCaseConstantSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        recase_constants(s, <[u8]>::to_ascii_uppercase)
    }
}
