use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::cast_close;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace inside of parentheses that only group.
pub struct ArbitraryParenthesesSpacingSniff;

impl Fixer for ArbitraryParenthesesSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ArbitraryParenthesesSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/ArbitraryParenthesesSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for open in (0..s.len()).rev() {
            if !s.is_punct(Some(open), b"(")
                || cast_close(s, open).is_some()
                || !only_groups(s, open)
            {
                continue;
            }
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            if s.next_non_whitespace(open) == Some(close) {
                continue;
            }
            for i in [close - 1, open + 1] {
                if s.is_phpcs_space(i) {
                    s.drop_phpcs_space(i);
                    changed = true;
                }
            }
        }
        changed
    }
}

const OWNERS: &[&[u8]] = &[
    b"array",
    b"list",
    b"function",
    b"fn",
    b"use",
    b"class",
    b"while",
    b"for",
    b"foreach",
    b"switch",
    b"if",
    b"elseif",
    b"catch",
    b"declare",
    b"match",
    b"isset",
    b"empty",
    b"unset",
    b"include",
    b"include_once",
    b"require",
    b"require_once",
    b"static",
    b"throw",
    b"yield",
    b"from",
    b"clone",
];

fn only_groups(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return true;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Ident | Kind::Variable => false,
        Kind::Keyword => {
            let is_yield_from = t.value.len() > 5 && t.value[..5].eq_ignore_ascii_case(b"yield");
            let before = s.prev_meaningful(p);
            !is_yield_from
                && !s.is_any_keyword(Some(p), OWNERS)
                && !s.is_any_punct(before, &[b"->", b"?->", b"::"])
                && !s.is_keyword(before, b"function")
        }
        Kind::Punct => match t.value.as_slice() {
            b")" | b"]" => false,
            b"&" => !s.is_any_keyword(s.prev_meaningful(p), &[b"function", b"fn"]),
            b"}" => s.match_backward(p).is_some_and(|brace| {
                let before = s.prev_meaningful(brace);
                !s.is_any_punct(before, &[b"->", b"?->", b"::"])
                    && before.is_none_or(|b| s.at(b).value != b"$")
            }),
            _ => true,
        },
        _ => true,
    }
}
