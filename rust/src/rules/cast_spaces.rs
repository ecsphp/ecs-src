use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Normalizes a cast to "(int) $x": no spaces inside, a single one after, or
/// none with the space "none".
#[derive(Clone, Copy, Default)]
pub struct CastSpaces {
    pub none: bool,
}

impl Fixer for CastSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\CastSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/CastSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(space) = options.get("space").and_then(Value::as_str) {
            f.none = space == "none";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(type_idx) = s.phpcs_cast_type_at(i) {
                let inner_space = s.kind(type_idx + 1) == Kind::Whitespace;
                let close = type_idx + 1 + usize::from(inner_space);
                if self.none {
                    if close + 1 < s.len() && s.kind(close + 1) == Kind::Whitespace {
                        s.remove_at(close + 1);
                        changed = true;
                    }
                } else if close + 1 < s.len() {
                    if s.kind(close + 1) != Kind::Whitespace {
                        s.insert_at(close + 1, Token::new(Kind::Whitespace, b" "));
                        changed = true;
                    } else if s.is_inline_space(close + 1) && s.at(close + 1).value != b" " {
                        s.set_value(close + 1, b" ");
                        changed = true;
                    }
                }
                if inner_space {
                    s.remove_at(type_idx + 1);
                    changed = true;
                }
                if type_idx > i + 1 {
                    s.remove_at(i + 1);
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}
