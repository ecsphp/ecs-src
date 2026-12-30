use crate::array_items::ensure_whitespace;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Normalizes the return type colon: "function f() :int" -> "function f(): int",
/// or with space_before "one" to "function f() : int".
#[derive(Clone, Copy, Default)]
pub struct ReturnTypeDeclaration {
    pub space_before_one: bool,
}

impl Fixer for ReturnTypeDeclaration {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/ReturnTypeDeclarationFixer.php")
    }

    fn priority(&self) -> i32 {
        -17
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(space) = options.get("space_before").and_then(Value::as_str) {
            f.space_before_one = space == "one";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if !s.is_punct(Some(i), b":") || !(s.is_return_type_colon(i) || s.is_enum_type_colon(i))
            {
                continue;
            }
            changed |= ensure_whitespace(s, i + 1, 0, b" ");
            if s.kind(i - 1) != Kind::Whitespace {
                changed |= self.space_before_one && ensure_whitespace(s, i, 0, b" ");
            } else if !s
                .prev_non_whitespace(i)
                .is_some_and(|p| s.at(p).is_comment())
            {
                if self.space_before_one {
                    changed |= ensure_whitespace(s, i - 1, 0, b" ");
                } else {
                    s.remove_at(i - 1);
                    changed = true;
                }
            }
        }
        changed
    }
}
