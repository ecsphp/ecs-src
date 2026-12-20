use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Rewrites long cast names to the short form: "(integer)" -> "(int)".
pub struct ShortScalarCast;

impl Fixer for ShortScalarCast {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\ShortScalarCastFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/ShortScalarCastFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some(type_idx) = s.cast_type_at(i) else {
                continue;
            };
            let short: &[u8] = match s.at(type_idx).value.to_ascii_lowercase().as_slice() {
                b"integer" => b"int",
                b"boolean" => b"bool",
                b"double" | b"real" => b"float",
                b"binary" => b"string",
                _ => continue,
            };
            s.set_value(type_idx, short);
            changed = true;
        }
        changed
    }
}
