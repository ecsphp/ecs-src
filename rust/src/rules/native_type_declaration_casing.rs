use super::ternary_operator_spaces::is_nullable_type;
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
            if !matches!(t.kind, Kind::Ident | Kind::Keyword) || !t.names_native_type() {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            if t.value != lower && is_type(s, i) {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// Like NativeTypeDeclarationCasingFixer, which looks at the tokens around only.
fn is_type(s: &Stream, i: usize) -> bool {
    let (prev, next) = (s.prev_meaningful(i), s.next_meaningful(i));
    if s.is_any_punct(prev, &[b"=", b"->", b"::", b"\\"])
        || s.is_keyword(prev, b"case")
        || s.is_any_punct(next, &[b"=", b"\\"])
    {
        return false;
    }
    let is_glue = |at: Option<usize>| {
        s.is_punct(at, b"|") && at.is_some_and(|at| s.declared_type(at).is_some())
    };
    s.is_keyword(prev, b"const")
        || (s.is_punct(prev, b"?") && prev.is_some_and(|p| is_nullable_type(s, p)))
        || (s.is_punct(prev, b":")
            && prev.is_some_and(|p| s.is_return_type_colon(p) || s.is_enum_type_colon(p)))
        || is_glue(prev)
        || is_glue(next)
        || next.is_some_and(|n| s.kind(n) == Kind::Variable)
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
