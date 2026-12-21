use super::array_syntax::to_brackets;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Converts "list($a, $b) = $c" to "[$a, $b] = $c".
pub struct ListSyntax;

impl Fixer for ListSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ListNotation/ListSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"list")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        to_brackets(s, b"list")
    }
}
