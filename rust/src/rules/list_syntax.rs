use super::array_syntax::{brackets_to_word, to_brackets};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Converts "list($a, $b) = $c" to "[$a, $b] = $c", or with the syntax "long"
/// the other way.
#[derive(Clone, Copy, Default)]
pub struct ListSyntax {
    pub long: bool,
}

impl Fixer for ListSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ListNotation/ListSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(syntax) = options.get("syntax").and_then(Value::as_str) {
            f.long = syntax == "long";
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        self.long || s.index().has_word(b"list")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !self.long {
            return to_brackets(s, b"list");
        }
        brackets_to_word(s, b"list", true)
    }
}
