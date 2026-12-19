use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Replaces the casts (boolean), (double), (integer) and (real), and drops (binary).
pub struct TypeCast;

impl Fixer for TypeCast {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\TypeCastSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/TypeCastSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let Some(name) = s.phpcs_cast_type_at(i) else {
                continue;
            };
            let replacement: &[u8] = match s.at(name).value.to_ascii_lowercase().as_slice() {
                b"boolean" => b"(bool)",
                b"integer" => b"(int)",
                b"double" | b"real" => b"(float)",
                b"binary" => b"",
                _ => continue,
            };
            let Some(mut close) = s.match_forward(i) else {
                continue;
            };
            if replacement.is_empty()
                && let Some(value) = s.next_non_whitespace(close)
            {
                close = value - 1;
            }
            for j in i..=close {
                s.clear(j);
            }
            s.set_value(i, replacement);
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}
