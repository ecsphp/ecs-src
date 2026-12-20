use super::native_function_casing::names_attribute;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the trailing comma of a single-line list: "[1, 2, ]" -> "[1, 2]".
pub struct NoTrailingCommaInSingleline;

impl Fixer for NoTrailingCommaInSingleline {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/NoTrailingCommaInSinglelineFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut close = s.len();
        while close > 0 {
            close -= 1;
            if !s.is_any_punct(Some(close), &[b")", b"]", b"}"])
                || !s.is_punct(s.prev_meaningful(close), b",")
            {
                continue;
            }
            let Some(open) = s.match_backward(close) else {
                continue;
            };
            if s.tokens()[open..=close].iter().any(|t| t.has_newline()) || !is_list(s, open) {
                continue;
            }
            let mut last = s.prev_meaningful(close);
            while let Some(comma) = last.filter(|_| s.is_punct(last, b",")) {
                s.remove_at(comma);
                last = s.prev_meaningful(comma);
            }
            while let Some(last) = last.filter(|&last| s.kind(last + 1) == Kind::Whitespace) {
                s.remove_at(last + 1);
            }
            // lists in this one can have trailing commas too
            close = close.min(s.len());
            changed = true;
        }
        changed
    }
}

/// The bracket opens an array, a group import or arguments, not those of a
/// closure or an attribute.
fn is_list(s: &Stream, open: usize) -> bool {
    let Some(prev) = s.prev_meaningful(open) else {
        return false;
    };
    match s.at(open).value.as_slice() {
        b"[" => !s.is_offset_open(open),
        b"{" => s.is_punct(Some(prev), b"\\"),
        _ => match s.kind(prev) {
            Kind::Variable => true,
            Kind::Ident => !is_attribute(s, prev),
            Kind::Punct => s.is_any_punct(Some(prev), &[b"]", b")"]),
            _ => s.is_any_keyword(
                Some(prev),
                &[b"array", b"list", b"class", b"static", b"isset", b"unset"],
            ),
        },
    }
}

/// The name that ends at i is the class of an attribute.
fn is_attribute(s: &Stream, i: usize) -> bool {
    let mut start = i;
    while let Some(separator) = s
        .prev_non_whitespace(start)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        start = separator;
        let Some(name) = s
            .prev_non_whitespace(separator)
            .filter(|&p| s.kind(p) == Kind::Ident)
        else {
            break;
        };
        start = name;
    }
    s.prev_meaningful(start)
        .is_some_and(|p| s.kind(p) == Kind::AttributeStart)
        || names_attribute(s, start)
}
