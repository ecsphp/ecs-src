use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Compares with "===" and "!==" instead of "==", "!=" and "<>".
pub struct DisallowEqualOperators;

impl Fixer for DisallowEqualOperators {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Operators\DisallowEqualOperatorsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Operators/DisallowEqualOperatorsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let strict: &[u8] = if s.is_punct(Some(i), b"==") {
                b"==="
            } else if s.is_any_punct(Some(i), &[b"!=", b"<>"]) {
                b"!=="
            } else {
                continue;
            };
            s.set_value(i, strict);
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}
