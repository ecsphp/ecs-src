use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes a leading UTF-8 byte order mark.
pub struct Encoding;

impl Fixer for Encoding {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\EncodingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/EncodingFixer.php")
    }

    fn priority(&self) -> i32 {
        100
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let Some(rest) = s
            .tokens()
            .first()
            .and_then(|t| t.value.strip_prefix(b"\xEF\xBB\xBF"))
        else {
            return false;
        };
        let rest = rest.to_vec();
        s.set_value(0, rest);
        true
    }
}
