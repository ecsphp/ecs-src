use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// "1_000" -> "1000"
pub struct DisallowNumericLiteralSeparator;

impl Fixer for DisallowNumericLiteralSeparator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Numbers\DisallowNumericLiteralSeparatorSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Numbers/DisallowNumericLiteralSeparatorSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) == Kind::Number && s.at(i).value.contains(&b'_') {
                let mut digits = s.at(i).value.to_vec();
                digits.retain(|&c| c != b'_');
                s.set_value(i, digits);
                changed = true;
            }
        }
        changed
    }
}
