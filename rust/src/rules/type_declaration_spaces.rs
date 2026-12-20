use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a single space between the type of a parameter or property and its
/// variable: "int  $x" -> "int $x".
pub struct TypeDeclarationSpaces;

impl Fixer for TypeDeclarationSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/TypeDeclarationSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::Variable {
                i += 1;
                continue;
            }
            let Some(p) = s
                .prev_non_whitespace(i)
                .filter(|&p| s.is_type_name(p) && declares_type(s, i, p))
            else {
                i += 1;
                continue;
            };
            if p + 1 == i {
                s.insert_at(i, Token::new(Kind::Whitespace, b" "));
                i += 1;
                changed = true;
            } else if s.is_inline_space(i - 1) && s.at(i - 1).value != b" " {
                s.set_value(i - 1, b" ");
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

fn declares_type(s: &Stream, variable: usize, type_end: usize) -> bool {
    s.enclosing_parameter_list(variable).is_some()
        || s.before_type(type_end)
            .is_some_and(|b| s.is_property_modifier(b))
}
