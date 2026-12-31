use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{cast_close, width};
use crate::rules::spaces_inside_parentheses::is_type_group;
use crate::sniff_options::{flag, size};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the whitespace inside of parentheses that only group.
#[derive(Clone, Copy, Default)]
pub struct ArbitraryParenthesesSpacingSniff {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            spacing: size(options, "spacing", self.spacing),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for open in (0..s.len()).rev() {
            if !s.is_punct(Some(open), b"(")
                || cast_close(s, open).is_some()
                || !only_groups(s, open)
                || is_type_group(s, open)
            {
                continue;
            }
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            if s.next_non_whitespace(open) == Some(close) {
                continue;
            }
            // the closer first, so the index of the opener stays
            changed |= self.fix_inside(s, close - 1, close);
            changed |= self.fix_inside(s, open + 1, open);
        }
        changed
    }
}

impl ArbitraryParenthesesSpacingSniff {
    /// Fixes the space at i, inside the parenthesis at paren.
    fn fix_inside(&self, s: &mut Stream, i: usize, paren: usize) -> bool {
        let expected = b" ".repeat(self.spacing);
        if !s.is_phpcs_space(i) {
            if self.spacing == 0 {
                return false;
            }
            s.insert_at(i.max(paren), Token::new(Kind::Whitespace, &expected));
            return true;
        }
        let keep = s.comment_newline(i);
        let has_newline = s.at(i).value[keep..]
            .iter()
            .any(|&c| c == b'\r' || c == b'\n');
        if has_newline {
            if self.ignore_newlines {
                return false;
            }
        } else if width(s, i) == self.spacing {
            return false;
        }
        if self.spacing == 0 {
            s.drop_phpcs_space(i);
            return true;
        }
        let value = [&s.at(i).value[..keep], &expected[..]].concat();
        if value == s.at(i).value {
            return false;
        }
        s.set_value(i, value);
        true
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
