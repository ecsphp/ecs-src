use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Normalizes the return type colon: "function f() :int" -> "function f(): int".
pub struct ReturnTypeDeclaration;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b":") && s.is_return_type_colon(i) {
                if i + 1 < s.len() {
                    if s.kind(i + 1) != Kind::Whitespace {
                        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                        changed = true;
                    } else if s.is_inline_space(i + 1) && s.at(i + 1).value != b" " {
                        s.set_value(i + 1, b" ");
                        changed = true;
                    }
                }
                if s.is_inline_space(i - 1) {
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
