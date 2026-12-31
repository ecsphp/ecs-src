use super::ternary_operator_spaces::is_nullable_type;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space in a nullable type: "? int" -> "?int".
pub struct NullableTypeDeclarationSniff;

impl Fixer for NullableTypeDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\NullableTypeDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Functions/NullableTypeDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            if s.is_punct(Some(i), b"?")
                && s.kind(i + 1) == Kind::Whitespace
                && is_nullable_type(s, i)
                && s.next_non_whitespace(i).is_some_and(|n| starts_type(s, n))
            {
                s.remove_at(i + 1);
                changed = true;
            } else {
                i += 1;
            }
        }
        changed
    }
}

fn starts_type(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        || s.is_punct(Some(i), b"\\")
        || s.is_any_keyword(Some(i), &[b"callable", b"static", b"array", b"namespace"])
}
