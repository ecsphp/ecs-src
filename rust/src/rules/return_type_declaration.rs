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
            if s.is_punct(Some(i), b":") && is_return_type_colon(s, i) {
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

/// The ":" at i follows the parameter list of a function, closure or arrow function.
fn is_return_type_colon(s: &Stream, i: usize) -> bool {
    let name = s
        .prev_non_whitespace(i)
        .filter(|&close| s.is_punct(Some(close), b")"))
        .and_then(|close| s.match_backward(close))
        .and_then(|open| s.prev_non_whitespace(open));
    let Some(n) = name else {
        return false;
    };
    if s.kind(n) == Kind::Ident {
        let mut before = s.prev_non_whitespace(n);
        if let Some(b) = before
            && s.is_punct(before, b"&")
        {
            before = s.prev_non_whitespace(b);
        }
        return s.is_keyword(before, b"function");
    }
    s.is_keyword(name, b"function") || s.is_keyword(name, b"fn")
}
