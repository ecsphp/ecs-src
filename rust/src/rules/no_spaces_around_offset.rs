use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes spaces around and just inside an offset: "$a [ 0 ]" -> "$a[0]".
/// The positions option keeps it to "inside" or "outside".
#[derive(Clone, Copy)]
pub struct NoSpacesAroundOffset {
    pub inside: bool,
    pub outside: bool,
}

impl Default for NoSpacesAroundOffset {
    fn default() -> Self {
        NoSpacesAroundOffset {
            inside: true,
            outside: true,
        }
    }
}

impl Fixer for NoSpacesAroundOffset {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoSpacesAroundOffsetFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(positions) = options.get("positions").and_then(Value::as_strings) {
            f.inside = positions.contains(&"inside");
            f.outside = positions.contains(&"outside");
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"[")
                && s.is_offset_open(i)
                && let Some(close) = s.match_forward(i)
            {
                if self.inside && close - 1 > i && s.is_inline_space(close - 1) {
                    s.remove_at(close - 1);
                    changed = true;
                }
                if self.inside && s.is_inline_space(i + 1) {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if self.outside && i > 0 && s.kind(i - 1) == Kind::Whitespace {
                    s.remove_at(i - 1);
                    i -= 1;
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}
