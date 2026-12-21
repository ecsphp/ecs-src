use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces die with exit.
pub struct NoAliasLanguageConstructCall;

impl Fixer for NoAliasLanguageConstructCall {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\NoAliasLanguageConstructCallFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/NoAliasLanguageConstructCallFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"die")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) == Kind::Ident
                && s.at(i).value.eq_ignore_ascii_case(b"die")
                && !is_name(s, i)
            {
                s.set_value(i, b"exit");
                changed = true;
            }
        }
        changed
    }
}

/// The "die" at i names a member, an argument, an enum case or a declaration.
fn is_name(s: &Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    let is_case = s.is_keyword(s.prev_meaningful(i), b"case")
        && (s.is_punct(next, b";") || s.is_punct(next, b"="));
    let prev = s.prev_non_whitespace(i);
    is_case
        || s.is_member_name(i)
        || next.is_some_and(|n| s.is_named_argument_colon(n))
        || s.is_punct(prev, b"\\")
        || [&b"function"[..], b"const", b"class", b"namespace", b"use"]
            .iter()
            .any(|word| s.is_keyword(prev, word))
}
