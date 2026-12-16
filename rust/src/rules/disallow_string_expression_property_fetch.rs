use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Converts "$a->{'b'}" to "$a->b".
pub struct DisallowStringExpressionPropertyFetch;

impl Fixer for DisallowStringExpressionPropertyFetch {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\DisallowStringExpressionPropertyFetchSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/DisallowStringExpressionPropertyFetchSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut fetches = Vec::new();
        for i in code_tokens(s) {
            if s.is_punct(Some(i), b"->")
                && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"{"))
                && s.is_punct(Some(open + 2), b"}")
                && s.kind(open + 1) == Kind::String
                && s.at(open + 1).part == Part::Whole
                && let Some(name) = property_name(&s.at(open + 1).value)
                && !s.is_punct(s.next_meaningful(open + 2), b"(")
            {
                fetches.push((open, name.to_vec()));
            }
        }
        let changed = !fetches.is_empty();
        for (open, name) in fetches {
            s.set_value(open + 1, name);
            s.clear(open);
            s.clear(open + 2);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The text of a quoted string that is also a valid name.
fn property_name(v: &[u8]) -> Option<&[u8]> {
    let (quote, rest) = v.split_first()?;
    let name = rest.strip_suffix(&[*quote])?;
    let is_start = |c: &u8| c.is_ascii_alphabetic() || *c == b'_' || *c >= 0x80;
    (matches!(quote, b'\'' | b'"')
        && name.first().is_some_and(is_start)
        && name.iter().all(|c| is_start(c) || c.is_ascii_digit()))
    .then_some(name)
}
