use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes whitespace and comments inside a namespace path: "A \ B" -> "A\B".
pub struct CleanNamespace;

impl Fixer for CleanNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\CleanNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/CleanNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            let is_use = s.is_keyword(Some(i), b"use");
            let is_closure_use = is_use && s.is_punct(s.next_non_whitespace(i), b"(");
            if (is_use || s.is_keyword(Some(i), b"namespace")) && !is_closure_use {
                changed |= collapse_path(s, i);
            }
            i += 1;
        }
        changed
    }
}

fn collapse_path(s: &mut Stream, from: usize) -> bool {
    let mut changed = false;
    let mut k = from + 1;
    while k < s.len() && !s.is_punct(Some(k), b";") && !s.is_punct(Some(k), b"{") {
        if s.at(k).is_trivia()
            && is_path_token(s, s.prev_meaningful(k).filter(|&p| p > from))
            && is_path_token(s, s.next_meaningful(k))
        {
            s.remove_at(k);
            changed = true;
        } else {
            k += 1;
        }
    }
    changed
}

fn is_path_token(s: &Stream, i: Option<usize>) -> bool {
    s.is_punct(i, b"\\") || i.is_some_and(|i| s.kind(i) == Kind::Ident)
}
