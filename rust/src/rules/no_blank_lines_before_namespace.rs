use super::blank_lines_before_namespace::fix_namespaces;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes blank lines before a namespace declaration.
pub struct NoBlankLinesBeforeNamespace;

impl Fixer for NoBlankLinesBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\NoBlankLinesBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/NoBlankLinesBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_namespaces(s, 0, 1)
    }
}
