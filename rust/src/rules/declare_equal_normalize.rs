use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the spaces around "=" in a declare header, or with the space
/// "single" puts one on each side.
#[derive(Clone, Copy, Default)]
pub struct DeclareEqualNormalize {
    pub single: bool,
}

impl Fixer for DeclareEqualNormalize {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/DeclareEqualNormalizeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(space) = options.get("space").and_then(Value::as_str) {
            f.single = space == "single";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if !s.is_punct(Some(i), b"=") || !is_inside_declare(s, i) {
                i += 1;
                continue;
            }
            if self.single {
                changed |= set_space(s, i + 1, i + 1);
                if set_space(s, i - 1, i) {
                    changed = true;
                    i += usize::from(s.is_punct(Some(i + 1), b"="));
                }
            } else {
                if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if s.kind(i - 1) == Kind::Whitespace {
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

/// Makes the whitespace at i one space, or adds one at the index new.
fn set_space(s: &mut Stream, i: usize, new: usize) -> bool {
    if i >= s.len() || s.kind(i) != Kind::Whitespace {
        s.insert_at(new, Token::new(Kind::Whitespace, b" "));
        return true;
    }
    if s.at(i).value == b" " {
        return false;
    }
    s.set_value(i, b" ");
    true
}

fn is_inside_declare(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b")" => depth += 1,
            b"(" if depth == 0 => return s.is_keyword(s.prev_non_whitespace(j), b"declare"),
            b"(" => depth -= 1,
            b";" if depth == 0 => return false,
            _ => {}
        }
    }
    false
}
