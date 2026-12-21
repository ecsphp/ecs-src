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
            let t = s.at(i);
            if !matches!(t.kind, Kind::Ident | Kind::Keyword) {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            if !matches!(lower.as_slice(), b"self" | b"static" | b"parent") || lower == t.value {
                continue;
            }
            // SELF/PARENT/STATIC can be constant names: "ObjectReference::SELF"
            // or "const string PARENT = ..."
            let prev = s.prev_non_whitespace(i);
            if [&b"->"[..], b"?->", b"::"]
                .iter()
                .any(|op| prev.is_some_and(|p| s.at(p).value == *op))
            {
                continue;
            }
            if s.next_non_whitespace(i)
                .is_some_and(|n| s.at(n).value == b"=")
            {
                continue;
            }
            s.set_value(i, lower);
            changed = true;
        }
        changed
    }
}
