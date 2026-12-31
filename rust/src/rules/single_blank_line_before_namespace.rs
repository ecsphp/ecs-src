use super::blank_lines_before_namespace::fix_namespaces;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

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
        fix_namespaces(s, 2, 2)
    }
}
