use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Uses self instead of static in a final class and an enum: "static::A" -> "self::A".
pub struct SelfStaticAccessor;

impl Fixer for SelfStaticAccessor {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\SelfStaticAccessorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/SelfStaticAccessorFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // whether each open brace belongs to a class-like, and to a final one
        let mut scopes: Vec<(bool, bool)> = Vec::new();
        for i in 0..s.len() {
            if s.is_punct(Some(i), b"{") {
                let class = s.brace_owner(i).filter(|&owner| s.is_class_like(owner));
                scopes.push((
                    class.is_some(),
                    class.is_some_and(|class| is_final(s, class)),
                ));
            } else if s.is_punct(Some(i), b"}") {
                scopes.pop();
            } else if s.is_keyword(Some(i), b"static")
                && scopes
                    .iter()
                    .rfind(|scope| scope.0)
                    .is_some_and(|scope| scope.1)
                && is_class_reference(s, i)
            {
                s.set_value(i, b"self");
                changed = true;
            }
        }
        changed
    }
}

fn is_final(s: &Stream, class: usize) -> bool {
    if s.is_keyword(Some(class), b"enum") {
        return true;
    }
    let mut prev = s.prev_meaningful(class);
    while let Some(p) = prev.filter(|&p| s.is_any_keyword(Some(p), &[b"abstract", b"readonly"])) {
        prev = s.prev_meaningful(p);
    }
    s.is_keyword(prev, b"final")
}

fn is_class_reference(s: &Stream, i: usize) -> bool {
    s.is_punct(s.next_non_whitespace(i), b"::") || s.is_keyword(s.prev_non_whitespace(i), b"new")
}
