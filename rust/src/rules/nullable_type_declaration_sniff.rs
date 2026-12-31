use std::path::Path;

use super::ternary_operator_spaces::is_nullable_type;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report};
use crate::phpcs_scope::is_inline_then;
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

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let is_nullable = |&i: &usize| f.is(i, b"?") && !is_inline_then(f, i);
        for i in (0..f.len()).filter(is_nullable) {
            let is_type = |i: usize| {
                f.kind(i) == Kind::Ident
                    || f.is_any_keyword(i, &[b"callable", b"static", b"array", b"namespace"])
            };
            if f.next_non_space(i + 1).is_some_and(|next| !is_type(next)) {
                let message = "There must not be a space between the question mark and the type in nullable type declarations";
                report.add(i, "UnexpectedCharactersFound", message);
            }
        }
        report.into_errors()
    }
}

fn starts_type(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        || s.is_punct(Some(i), b"\\")
        || s.is_any_keyword(Some(i), &[b"callable", b"static", b"array", b"namespace"])
}
