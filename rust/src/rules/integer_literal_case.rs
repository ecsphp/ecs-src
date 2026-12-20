use crate::fixer::{Fixer, SOURCE_BASE};
use crate::lexer::is_integer_literal;
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases the prefix and uppercases the digits of "0XfF" -> "0xFF".
pub struct IntegerLiteralCase;

impl Fixer for IntegerLiteralCase {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\IntegerLiteralCaseFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/IntegerLiteralCaseFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            // an overflowing literal is a float
            if t.kind != Kind::Number
                || t.value.len() < 2
                || t.value[0] != b'0'
                || !is_integer_literal(&t.value)
            {
                continue;
            }
            let digits = &t.value[2..];
            let fixed = match t.value[1] {
                b'x' | b'X' => [b"0x", digits.to_ascii_uppercase().as_slice()].concat(),
                b'b' | b'B' => [b"0b", digits].concat(),
                b'o' | b'O' => [b"0o", digits].concat(),
                _ => continue,
            };
            if fixed != t.value {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        changed
    }
}
