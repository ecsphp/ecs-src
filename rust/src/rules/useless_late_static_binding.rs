use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Uses self instead of static in a final class: "static::a()" -> "self::a()".
pub struct UselessLateStaticBinding;

impl Fixer for UselessLateStaticBinding {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\UselessLateStaticBindingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/UselessLateStaticBindingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Only a file with a static:: in a final class.
    fn is_candidate(&self, s: &Stream) -> bool {
        let index = s.index();
        index.has_word(b"static") && index.has_word(b"final")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // for each open brace: is it of a class-like, and of one right after "final"
        let mut scopes: Vec<(bool, bool)> = Vec::new();
        for i in code_tokens(s) {
            if s.is_punct(Some(i), b"{") {
                let class = s.brace_owner(i).filter(|&owner| s.is_class_like(owner));
                scopes.push((
                    class.is_some(),
                    class.is_some_and(|c| s.is_keyword(s.prev_meaningful(c), b"final")),
                ));
            } else if s.is_punct(Some(i), b"}") {
                scopes.pop();
            } else if s.is_keyword(Some(i), b"static")
                && s.is_punct(s.next_meaningful(i), b"::")
                && scopes
                    .iter()
                    .rfind(|scope| scope.0)
                    .is_some_and(|scope| scope.1)
            {
                s.set_value(i, b"self");
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
