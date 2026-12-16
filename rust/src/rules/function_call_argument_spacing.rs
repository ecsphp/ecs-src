use crate::calls::{punct, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::width;
use crate::stream::Stream;
use crate::token::{Kind, split_binary_prefix};

/// No space before a comma between arguments and one after it: "a($b ,$c)" ->
/// "a($b, $c)".
pub struct FunctionCallArgumentSpacing;

impl Fixer for FunctionCallArgumentSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\FunctionCallArgumentSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Functions/FunctionCallArgumentSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut open = 0;
        while open < s.len() {
            if s.is_punct(Some(open), b"(")
                && let Some(close) = s.match_forward(open)
                && opens_arguments(s, open)
            {
                for comma in commas(s, open, close).into_iter().rev() {
                    changed |= fix_comma(s, comma);
                }
            }
            open += 1;
        }
        changed
    }
}

/// The "(" comes after a name, a variable, a ")" or a dynamic name.
fn opens_arguments(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return false;
    };
    let is_callee = match s.kind(p) {
        Kind::Variable => return true,
        Kind::Ident => true,
        Kind::Keyword => s.is_any_keyword(
            Some(p),
            &[b"isset", b"unset", b"self", b"static", b"parent"],
        ),
        Kind::Punct if s.at(p).value == b")" => return true,
        Kind::Punct if s.at(p).value == b"}" => {
            let before = s.match_backward(p).and_then(|o| s.prev_meaningful(o));
            return before
                .is_some_and(|b| matches!(&*s.at(b).value, b"->" | b"?->" | b"::" | b"$"));
        }
        _ => false,
    };
    let mut before = s.prev_meaningful(p);
    while let Some(b) = before.filter(|&b| s.at(b).value == b"&") {
        before = s.prev_meaningful(b);
    }
    is_callee && !s.is_any_keyword(before, &[b"function", b"class"])
}

fn commas(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut commas = Vec::new();
    let mut i = open + 1;
    while i < close {
        let end = match s.kind(i) {
            Kind::AttributeStart => s.attribute_end(i),
            Kind::Punct => match &*s.at(i).value {
                b"(" | b"[" | b"{" => s.match_forward(i),
                b"," => {
                    commas.push(i);
                    None
                }
                _ => None,
            },
            _ => None,
        };
        i = end.unwrap_or(i).max(i) + 1;
    }
    commas
}

fn fix_comma(s: &mut Stream, mut comma: usize) -> bool {
    let mut changed = false;
    if s.is_phpcs_space(comma - 1)
        && let Some(prev) = s.prev_meaningful(comma - 1)
        && !ends_heredoc(s, prev)
    {
        if has_line_break(s, prev, comma) {
            s.remove_at(comma);
            s.insert_at(prev + 1, punct(b","));
            // like PHP_CodeSniffer, the space after it waits for the next run
            return true;
        }
        if s.drop_phpcs_space(comma - 1) {
            comma -= 1;
        }
        changed = true;
    }
    if comma + 1 >= s.len() {
        return changed;
    }
    if s.kind(comma + 1) != Kind::Whitespace {
        if s.is_punct(Some(comma + 1), b")") {
            return changed;
        }
        s.insert_at(comma + 1, space());
        return true;
    }
    let is_inline = s
        .next_meaningful(comma)
        .is_some_and(|next| !has_line_break(s, comma, next));
    if is_inline && width(s, comma + 1) > 1 {
        s.set_value(comma + 1, b" ");
        changed = true;
    }
    changed
}

fn has_line_break(s: &Stream, from: usize, to: usize) -> bool {
    s.tokens()[from + 1..to]
        .iter()
        .any(|t| t.value.iter().any(|c| matches!(c, b'\r' | b'\n')))
}

/// The token at i ends a heredoc or nowdoc, also one with variables.
fn ends_heredoc(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::String
        && s.at(i).closes_string()
        && (0..=i)
            .rev()
            .find(|&j| s.at(j).opens_string())
            .is_some_and(|j| split_binary_prefix(&s.at(j).value).1.starts_with(b"<<<"))
}
