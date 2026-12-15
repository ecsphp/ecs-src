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
                && is_native_type(&lower)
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

fn is_native_type(lower: &[u8]) -> bool {
    matches!(
        lower,
        b"int"
            | b"string"
            | b"bool"
            | b"float"
            | b"void"
            | b"array"
            | b"iterable"
            | b"object"
            | b"mixed"
            | b"null"
            | b"false"
            | b"true"
            | b"never"
            | b"callable"
            | b"self"
            | b"parent"
            | b"static"
    )
}

fn follows_type_boundary(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_non_whitespace(i).map(|p| s.at(p)) else {
        return false;
    };
    match prev.kind {
        Kind::Punct => matches!(
            prev.value.as_slice(),
            b"(" | b"," | b"|" | b"?" | b"&" | b":"
        ),
        Kind::Keyword => matches!(
            prev.value.to_ascii_lowercase().as_slice(),
            b"public"
                | b"private"
                | b"protected"
                | b"static"
                | b"readonly"
                | b"var"
                | b"public(set)"
                | b"protected(set)"
                | b"private(set)"
        ),
        _ => false,
    }
}

fn precedes_type_boundary(s: &Stream, i: usize) -> bool {
    s.next_non_whitespace(i)
        .map(|n| s.at(n))
        .is_some_and(|next| {
            next.kind == Kind::Variable
                || (next.kind == Kind::Punct
                    && matches!(next.value.as_slice(), b"|" | b"&" | b"{" | b";"))
        })
}
