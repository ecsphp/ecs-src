use crate::calls::{ident, is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns "get_class($a)" into "$a::class".
pub struct GetClassToClassKeyword;

impl Fixer for GetClassToClassKeyword {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\GetClassToClassKeywordFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/GetClassToClassKeywordFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if !s.at(i).value.eq_ignore_ascii_case(b"get_class") || !is_global_call(s, i) {
                continue;
            }
            let Some((variable, open, close)) = variable_argument(s, i) else {
                continue;
            };
            for j in open..=close {
                if !s.at(j).is_trivia() || s.at(j).value.is_empty() {
                    s.clear_and_merge_space(j);
                }
            }
            if let Some(slash) = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\")) {
                s.clear(slash);
            }
            s.replace_range(i, i, vec![variable, punct(b"::"), ident(b"class")]);
            changed = true;
        }
        changed
    }
}

/// The only argument when it is a variable other than $this, and the parentheses.
fn variable_argument(s: &Stream, name: usize) -> Option<(Token, usize, usize)> {
    let open = s.next_meaningful(name)?;
    let close = s.match_forward(open)?;
    let is_grouping = |i: usize| s.is_any_punct(Some(i), &[b"(", b")"]);
    let mut tokens = (open + 1..close).filter(|&i| !s.at(i).is_trivia() && !is_grouping(i));
    let variable = s.at(tokens.next()?);
    let is_converted = tokens.next().is_none()
        && variable.kind == Kind::Variable
        && !variable.value.eq_ignore_ascii_case(b"$this");
    is_converted.then(|| (variable.clone(), open, close))
}
