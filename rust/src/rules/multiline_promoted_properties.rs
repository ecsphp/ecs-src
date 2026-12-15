use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::INDENT;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each parameter of a constructor with promoted properties on its own line.
pub struct MultilinePromotedProperties;

impl Fixer for MultilinePromotedProperties {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\MultilinePromotedPropertiesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/MultilinePromotedPropertiesFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // from the end, as it adds tokens
        for i in (0..s.len()).rev() {
            let is_constructor = s.kind(i) == Kind::Ident
                && s.at(i).value.eq_ignore_ascii_case(b"__construct")
                && s.is_keyword(s.prev_meaningful(i), b"function");
            let Some(open) = s.next_meaningful(i).filter(|_| is_constructor) else {
                continue;
            };
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            let has_promotion = (open..close)
                .any(|j| s.is_any_keyword(Some(j), &[b"public", b"protected", b"private"]));
            if has_promotion {
                changed |= split_parameters(s, open, close);
            }
        }
        changed
    }
}

fn split_parameters(s: &mut Stream, open: usize, close: usize) -> bool {
    let line = [&b"\n"[..], &s.detect_indent(open)].concat();
    let indented_line = [line.as_slice(), INDENT].concat();
    let mut starts = vec![open + 1];
    let mut i = open + 1;
    while i < close {
        if s.is_punct(Some(i), b",") {
            starts.push(i + 1);
        } else if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i).unwrap_or(i);
        } else if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    // no parameter follows a trailing comma
    starts.pop_if(|start| s.next_meaningful(*start - 1) == Some(close));

    let mut changed = if s.kind(close - 1) == Kind::Whitespace {
        set_space(s, close - 1, &line)
    } else {
        s.insert_at(close, Token::new(Kind::Whitespace, line));
        true
    };
    for start in starts.into_iter().rev() {
        changed |= set_space(s, start, &indented_line);
    }
    changed
}

/// Writes space over the whitespace at i, or before the token at i.
fn set_space(s: &mut Stream, i: usize, space: &[u8]) -> bool {
    if s.kind(i) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, space));
        return true;
    }
    if s.at(i).value == space {
        return false;
    }
    s.set_value(i, space);
    true
}
