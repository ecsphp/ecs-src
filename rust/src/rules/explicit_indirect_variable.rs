use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds braces to an indirect variable: "$$a" -> "${$a}", "$a->$b" -> "$a->{$b}".
pub struct ExplicitIndirectVariable;

impl Fixer for ExplicitIndirectVariable {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\ExplicitIndirectVariableFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/ExplicitIndirectVariableFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if s.kind(i) != Kind::Variable || s.at(i).value.len() < 2 {
                continue;
            }
            let is_indirect = s.prev_non_whitespace(i).is_some_and(|p| {
                s.at(p).is(Kind::Variable, b"$")
                    || s.is_punct(Some(p), b"->")
                    || s.is_punct(Some(p), b"?->")
            });
            if is_indirect {
                s.insert_at(i + 1, Token::new(Kind::Punct, b"}"));
                s.insert_at(i, Token::new(Kind::Punct, b"{"));
                changed = true;
            }
        }
        changed
    }
}
