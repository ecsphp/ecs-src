use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases native types in declarations: "function f(INT $x)" -> "int $x".
pub struct NativeTypeDeclarationCasing;

impl Fixer for NativeTypeDeclarationCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\NativeTypeDeclarationCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/NativeTypeDeclarationCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !matches!(t.kind, Kind::Ident | Kind::Keyword) {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            if t.value != lower
                && t.names_native_type()
                && follows_type_boundary(s, i)
                && precedes_type_boundary(s, i)
            {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

pub(super) fn follows_type_boundary(s: &Stream, i: usize) -> bool {
    s.prev_non_whitespace(i).is_some_and(|p| {
        s.is_property_modifier(p)
            || (s.kind(p) == Kind::Punct
                && matches!(
                    s.at(p).value.as_slice(),
                    b"(" | b"," | b"|" | b"?" | b"&" | b":"
                ))
    })
}

pub(super) fn precedes_type_boundary(s: &Stream, i: usize) -> bool {
    s.next_non_whitespace(i)
        .map(|n| s.at(n))
        .is_some_and(|next| {
            next.kind == Kind::Variable
                || (next.kind == Kind::Punct
                    && matches!(next.value.as_slice(), b"|" | b"&" | b"{" | b";"))
        })
}
