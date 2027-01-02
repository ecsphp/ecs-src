use super::no_trailing_comma_in_singleline::Destructurings;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use std::collections::BTreeMap;

/// Converts "array(1, 2)" to "[1, 2]", or with the long syntax the other way.
#[derive(Clone, Copy, Default)]
pub struct ArraySyntax {
    pub long: bool,
}

impl Fixer for ArraySyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/ArraySyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(syntax) = options.get("syntax").and_then(Value::as_str) {
            f.long = syntax == "long";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.long {
            return to_long(s);
        }
        to_brackets(s, b"array")
    }
}

/// Rewrites every array "[...]" to "array(...)".
fn to_long(s: &mut Stream) -> bool {
    brackets_to_word(s, b"array", false)
}

/// Rewrites every "[...]" that is a destructuring, or every one that is not,
/// to "word(...)".
pub(super) fn brackets_to_word(s: &mut Stream, word: &[u8], destructuring: bool) -> bool {
    let mut inserts = BTreeMap::new();
    let destructurings = Destructurings::new(s);
    for i in (0..s.len()).rev() {
        if !s.is_punct(Some(i), b"[")
            || s.is_offset_open(i)
            || destructurings.contains(i) != destructuring
        {
            continue;
        }
        let Some(close) = s.match_forward(i) else {
            continue;
        };
        s.set_value(close, b")");
        s.set_value(i, b"(");
        inserts.insert(i, vec![Token::new(Kind::Keyword, word)]);
    }
    s.insert_all(inserts)
}

/// Rewrites every "word(...)" construct to "[...]".
pub(super) fn to_brackets(s: &mut Stream, word: &[u8]) -> bool {
    let mut changed = false;
    for i in 0.. {
        if i >= s.len() {
            break;
        }
        if s.is_keyword(Some(i), word)
            && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
            && let Some(close) = s.match_forward(open)
        {
            s.set_value(close, b"]");
            s.set_value(open, b"[");
            s.remove_and_merge_space(i);
            changed = true;
        }
    }
    changed
}
