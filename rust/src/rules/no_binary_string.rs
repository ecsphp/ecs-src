use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::split_binary_prefix;

/// Removes the binary prefix of a string: b'x' -> 'x'.
pub struct NoBinaryString;

impl Fixer for NoBinaryString {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\NoBinaryStringFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/NoBinaryStringFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            let (prefix, rest) = split_binary_prefix(&t.value);
            if t.opens_string() && !prefix.is_empty() {
                let rest = rest.to_vec();
                s.set_value(i, rest);
                changed = true;
            }
        }
        changed
    }
}
