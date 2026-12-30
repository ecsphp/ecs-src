use super::no_whitespace_before_comma_in_array::array_commas;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a space after a comma in an array: "[1,2]" -> "[1, 2]". With
/// ensure_single_space more spaces or tabs become one space too.
#[derive(Clone, Copy, Default)]
pub struct WhitespaceAfterCommaInArray {
    pub ensure_single_space: bool,
}

impl Fixer for WhitespaceAfterCommaInArray {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\WhitespaceAfterCommaInArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/WhitespaceAfterCommaInArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("ensure_single_space").and_then(Value::as_bool) {
            f.ensure_single_space = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for &comma in array_commas(s).iter().rev() {
            let next = comma + 1;
            if s.kind(next) != Kind::Whitespace {
                s.insert_at(next, Token::new(Kind::Whitespace, b" "));
                changed = true;
            } else if self.ensure_single_space
                && s.at(next).value != b" "
                && is_horizontal(s, next)
                && (!s.at(next + 1).is_comment() || is_horizontal(s, next + 2))
            {
                s.set_value(next, b" ");
                changed = true;
            }
        }
        changed
    }
}

/// Spaces and tabs only.
fn is_horizontal(s: &Stream, i: usize) -> bool {
    i < s.len()
        && s.kind(i) == Kind::Whitespace
        && !s.at(i).value.is_empty()
        && s.at(i).value.iter().all(|b| matches!(b, b' ' | b'\t'))
}
