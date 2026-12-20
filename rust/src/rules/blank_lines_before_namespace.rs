use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Keeps exactly one blank line before a namespace declaration.
pub struct BlankLinesBeforeNamespace;

impl Fixer for BlankLinesBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/BlankLinesBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -31
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            if !s.is_keyword(Some(i), b"namespace") || s.is_member_name(i) {
                continue;
            }
            let prev = s.at(i - 1);
            if prev.kind != Kind::Whitespace || !prev.has_newline() {
                continue;
            }
            let indent = prev
                .value
                .iter()
                .rposition(|&c| c == b'\n')
                .map_or(0, |p| p + 1);
            let want = [b"\n\n", &prev.value[indent..]].concat();
            if prev.value != want {
                s.set_value(i - 1, want);
                changed = true;
            }
        }
        changed
    }
}
