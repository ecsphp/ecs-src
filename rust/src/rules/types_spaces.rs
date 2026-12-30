use crate::analysis::TypeOwner;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes single-line whitespace around "|" and "&" of a type and of a catch,
/// or with space "single" puts one space on each side.
#[derive(Clone, Copy, Default)]
pub struct TypesSpaces {
    pub single: bool,
    pub catch_single: bool,
}

impl Fixer for TypesSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/TypesSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let is_single = |key: &str| {
            options
                .get(key)
                .and_then(Value::as_str)
                .map(|v| v == "single")
        };
        if let Some(single) = is_single("space") {
            f.single = single;
        }
        f.catch_single = is_single("space_multiple_catch").unwrap_or(f.single);
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_punct(Some(i), &[b"|", b"&"])
                && let Some((_, _, owner)) = s.declared_type(i)
            {
                let single = match owner {
                    TypeOwner::Catch => self.catch_single,
                    _ => self.single,
                };
                let (at, spaced) = space_operator(s, i, single);
                i = at;
                changed |= spaced;
            }
            i += 1;
        }
        changed
    }
}

/// Spaces the operator at i and returns its new index.
fn space_operator(s: &mut Stream, mut i: usize, single: bool) -> (usize, bool) {
    let mut changed = false;
    if s.is_inline_space(i + 1) {
        if !single {
            s.remove_at(i + 1);
            changed = true;
        } else if s.at(i + 1).value != b" " {
            s.set_value(i + 1, b" ");
            changed = true;
        }
    } else if single && i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace {
        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
        changed = true;
    }
    if i == 0 {
        return (i, changed);
    }
    if s.is_inline_space(i - 1) {
        if !single {
            s.remove_at(i - 1);
            i -= 1;
            changed = true;
        } else if s.at(i - 1).value != b" " {
            s.set_value(i - 1, b" ");
            changed = true;
        }
    } else if single && s.kind(i - 1) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, b" "));
        i += 1;
        changed = true;
    }
    (i, changed)
}
