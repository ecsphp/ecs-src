use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases self, static and parent.
pub struct LowercaseStaticReference;

impl Fixer for LowercaseStaticReference {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\LowercaseStaticReferenceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/LowercaseStaticReferenceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"self", b"static", b"parent"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if is_reference_to_fix(s, i) {
                let lower = s.at(i).value.to_ascii_lowercase();
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// LowercaseStaticReferenceFixer::isTokenToFix
fn is_reference_to_fix(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    if !matches!(t.kind, Kind::Ident | Kind::Keyword) {
        return false;
    }
    let lower = t.value.to_ascii_lowercase();
    if !matches!(lower.as_slice(), b"self" | b"static" | b"parent") || lower == t.value {
        return false;
    }
    let next = s.next_meaningful(i);
    if s.is_punct(next, b"::") {
        return true;
    }
    let before_variable = next.is_some_and(|n| s.kind(n) == Kind::Variable);
    if !before_variable && !s.is_any_punct(next, &[b"|", b"(", b")", b"{", b";"]) {
        return false;
    }
    let prev = s.prev_meaningful(i);
    if s.is_keyword(prev, b"instanceof") {
        return true;
    }
    if s.is_keyword(prev, b"case") {
        return !s.is_punct(next, b";");
    }
    if !s.is_any_keyword(prev, &[b"new", b"private", b"protected", b"public"])
        && !s.is_any_punct(prev, &[b"?", b":", b"|", b"(", b"{"])
    {
        return false;
    }
    let is_parenthesized = s.is_punct(prev, b"(") && s.is_punct(next, b")");
    !is_parenthesized && !(lower == b"static" && before_variable)
}
