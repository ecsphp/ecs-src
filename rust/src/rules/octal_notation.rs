use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Writes octal numbers with a prefix: "0755" -> "0o755".
pub struct OctalNotation;

impl Fixer for OctalNotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\OctalNotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/OctalNotationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) == Kind::Number
                && !is_string_offset(s, i)
                && let Some(v) = explicit_octal(&s.at(i).value)
            {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn explicit_octal(v: &[u8]) -> Option<Vec<u8>> {
    let rest = v.strip_prefix(b"0")?;
    let is_octal = rest.iter().all(|c| matches!(c, b'0'..=b'7' | b'_'));
    let digits = rest.iter().position(|&c| c != b'_')?;
    is_octal.then(|| [b"0o", &rest[digits..]].concat())
}

/// The key in "$a[077]" inside a string is the text "077".
fn is_string_offset(s: &Stream, i: usize) -> bool {
    let is_text = |j: usize| s.kind(j) == Kind::String && s.at(j).part != Part::Whole;
    i >= 3
        && s.is_punct(Some(i - 1), b"[")
        && s.kind(i - 2) == Kind::Variable
        && is_text(i - 3)
        && !s.at(i - 3).value.ends_with(b"{")
}
