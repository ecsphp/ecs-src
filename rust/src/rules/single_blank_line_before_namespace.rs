use crate::calls::is_namespace_operator;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Leaves one blank line before a namespace that starts a line.
pub struct SingleBlankLineBeforeNamespace;

impl Fixer for SingleBlankLineBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\SingleBlankLineBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/SingleBlankLineBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            let space = s.at(i - 1);
            if s.is_keyword(Some(i), b"namespace")
                && !is_namespace_operator(s, i)
                && !s.is_member_name(i)
                && space.kind == Kind::Whitespace
                && space.has_newline()
                && space.value != b"\n\n"
            {
                s.set_value(i - 1, b"\n\n");
                changed = true;
            }
        }
        changed
    }
}
