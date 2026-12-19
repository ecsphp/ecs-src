use crate::calls::is_namespace_operator;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// "namespace  A ;" -> "namespace A;", and "namespace A { ... }" -> "namespace A; ..."
pub struct SlevomatNamespaceDeclaration;

impl Fixer for SlevomatNamespaceDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/NamespaceDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_declaration = |s: &Stream, i: usize| {
            s.is_keyword(Some(i), b"namespace") && !is_namespace_operator(s, i)
        };
        // "namespace { ... }" has no other form
        let has_global =
            (0..s.len()).any(|i| is_declaration(s, i) && s.is_punct(s.next_meaningful(i), b"{"));
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !is_declaration(s, i) {
                continue;
            }
            let Some(end) = s.next_punct(i, &[b";", b"{"]) else {
                continue;
            };
            if s.is_punct(Some(end), b"{") {
                let Some(close) = s.match_forward(end).filter(|_| !has_global) else {
                    continue;
                };
                s.remove_at(close);
                s.set_value(end, b";");
                changed = true;
            }
            if s.kind(end - 1) == Kind::Whitespace && !s.at(end - 2).is_comment() {
                s.remove_at(end - 1);
                changed = true;
            }
            if s.kind(i + 1) == Kind::Whitespace && s.at(i + 1).value != b" " {
                s.set_value(i + 1, b" ");
                changed = true;
            }
        }
        changed
    }
}
