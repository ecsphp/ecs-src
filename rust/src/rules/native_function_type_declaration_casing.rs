use super::native_type_declaration_casing::{follows_type_boundary, precedes_type_boundary};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases native types in the signature of a function.
pub struct NativeFunctionTypeDeclarationCasing;

impl Fixer for NativeFunctionTypeDeclarationCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\NativeFunctionTypeDeclarationCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/NativeFunctionTypeDeclarationCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            let lower = t.value.to_ascii_lowercase();
            if matches!(t.kind, Kind::Ident | Kind::Keyword)
                && t.value != lower
                && t.names_native_type()
                && (is_parameter_type(s, i) || is_return_type(s, i))
            {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

fn is_parameter_type(s: &Stream, i: usize) -> bool {
    follows_type_boundary(s, i)
        && precedes_type_boundary(s, i)
        && s.enclosing_parameter_list(i).is_some()
}

fn is_return_type(s: &Stream, i: usize) -> bool {
    let mut prev = s.prev_non_whitespace(i);
    while let Some(p) = prev {
        if s.is_punct(prev, b":") {
            return s.is_return_type_colon(p);
        }
        if s.kind(p) != Kind::Ident && !s.is_any_punct(prev, &[b"?", b"|", b"&", b"\\"]) {
            return false;
        }
        prev = s.prev_non_whitespace(p);
    }
    false
}
