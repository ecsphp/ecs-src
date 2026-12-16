use super::trailing_array_comma::opens_short_array;
use crate::calls::{relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the parentheses around the operand of a language construct: "return ($a);" -> "return $a;".
pub struct LanguageConstructWithParentheses;

impl Fixer for LanguageConstructWithParentheses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\LanguageConstructWithParenthesesSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/LanguageConstructWithParenthesesSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while let Some((open, close)) = code_tokens(s)
            .into_iter()
            .find_map(|i| useless_parentheses(s, i))
        {
            let is_empty = s.next_meaningful(open) == Some(close);
            s.clear(close);
            s.clear(open);
            if s.kind(open - 1) != Kind::Whitespace && !is_empty {
                s.set(open, space());
            }
            relex(s);
            changed = true;
        }
        changed
    }
}

const CONSTRUCTS: &[&[u8]] = &[
    b"break",
    b"continue",
    b"echo",
    b"include",
    b"include_once",
    b"print",
    b"require",
    b"require_once",
    b"return",
    b"throw",
    b"yield",
];

/// The parentheses after the construct at i, when they end the expression.
fn useless_parentheses(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let is_yield_from = || {
        s.kind(i) == Kind::Keyword && {
            let v = s.at(i).value.to_ascii_lowercase();
            v.starts_with(b"yield") && v.ends_with(b"from")
        }
    };
    let is_exit = is_exit(s, i);
    if !is_exit && !s.is_any_keyword(Some(i), CONSTRUCTS) && !is_yield_from() {
        return None;
    }
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    let is_empty = s.next_meaningful(open) == Some(close);
    let after = s.next_meaningful(close)?;
    let ends = s.is_any_punct(Some(after), &[b";", b")"])
        || (s.is_punct(Some(after), b"]")
            && s.match_backward(after)
                .is_some_and(|open| opens_short_array(s, open)));
    // "exit" takes no operand without its parentheses
    (ends && is_empty == is_exit).then_some((open, close))
}

fn is_exit(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    let mut prev = s.prev_meaningful(i);
    if s.is_punct(prev, b"\\") {
        prev = prev.and_then(|separator| s.prev_meaningful(separator));
        if prev.is_some_and(|p| s.kind(p) == Kind::Ident) || s.is_keyword(prev, b"namespace") {
            return false;
        }
    }
    t.kind == Kind::Ident
        && (t.value.eq_ignore_ascii_case(b"exit") || t.value.eq_ignore_ascii_case(b"die"))
        && !s.is_any_punct(prev, &[b"->", b"?->", b"::"])
        && !s.is_any_keyword(prev, &[b"function", b"new"])
}
