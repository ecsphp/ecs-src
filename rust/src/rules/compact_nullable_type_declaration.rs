use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace between a nullable "?" and its type.
pub struct CompactNullableTypeDeclaration;

impl Fixer for CompactNullableTypeDeclaration {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\CompactNullableTypeDeclarationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/CompactNullableTypeDeclarationFixer.php")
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
                && is_type_name(s, i + 2)
                && is_nullable_position(s, i)
            {
                s.remove_at(i + 1);
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

/// A nullable "?" follows ":", "(", ",", "|" or a modifier; a ternary "?"
/// follows an expression.
fn is_nullable_position(s: &Stream, i: usize) -> bool {
    let Some(p) = s.prev_non_whitespace(i) else {
        return false;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Punct => matches!(t.value.as_slice(), b":" | b"(" | b"," | b"|"),
        Kind::Keyword => matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"public"
                | b"private"
                | b"protected"
                | b"readonly"
                | b"static"
                | b"var"
                | b"public(set)"
                | b"protected(set)"
                | b"private(set)"
        ),
        _ => false,
    }
}

fn is_type_name(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        || s.is_punct(Some(i), b"\\")
        || [&b"array"[..], b"callable", b"static"]
            .iter()
            .any(|word| s.is_keyword(Some(i), word))
}
