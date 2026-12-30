use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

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
        // whether each open brace belongs to a class-like or a closure, and to a final class
        let mut scopes: Vec<(bool, bool)> = Vec::new();
        for i in 0..s.len() {
            if s.is_punct(Some(i), b"{") {
                let owner = s.brace_owner(i);
                let is_class = owner.is_some_and(|owner| s.is_class_like(owner));
                scopes.push((
                    is_class || owner.is_some_and(|owner| is_closure(s, owner)),
                    is_class && owner.is_some_and(|class| is_final(s, class)),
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
    let is_anonymous = s
        .next_meaningful(class)
        .is_some_and(|name| s.kind(name) != Kind::Ident);
    if is_anonymous || s.is_keyword(Some(class), b"enum") {
        return true;
    }
    let mut prev = s.prev_meaningful(class);
    while let Some(p) = prev.filter(|&p| s.is_any_keyword(Some(p), &[b"abstract", b"readonly"])) {
        prev = s.prev_meaningful(p);
    }
    s.is_keyword(prev, b"final")
}

/// "static" can be another class in a closure.
fn is_closure(s: &Stream, function: usize) -> bool {
    let mut next = s.next_meaningful(function);
    if s.is_punct(next, b"&") {
        next = next.and_then(|reference| s.next_meaningful(reference));
    }
    s.is_keyword(Some(function), b"function") && s.is_punct(next, b"(")
}

fn is_class_reference(s: &Stream, i: usize) -> bool {
    s.is_punct(s.next_meaningful(i), b"::")
        || s.is_any_keyword(s.prev_meaningful(i), &[b"new", b"instanceof"])
}
