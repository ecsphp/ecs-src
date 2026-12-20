use super::slevomat_require_trailing_comma_in_call::{opens_call, spans_lines};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Removes the comma after the last argument of a call.
pub struct DisallowTrailingCommaInCall;

impl Fixer for DisallowTrailingCommaInCall {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInCallSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/DisallowTrailingCommaInCallSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let found: Vec<(usize, usize)> = code_tokens(s)
            .into_iter()
            .filter(|&open| s.is_punct(Some(open), b"(") && opens_call(s, open))
            .filter_map(|open| s.match_forward(open))
            .filter_map(|close| Some((s.prev_meaningful(close)?, close)))
            .collect();
        remove_commas(s, found)
    }
}

/// Takes what can be the comma and the ")" after it.
pub(super) fn remove_commas(s: &mut Stream, mut ends: Vec<(usize, usize)>) -> bool {
    ends.retain(|&(last, _)| s.is_punct(Some(last), b","));
    for &(comma, close) in &ends {
        if spans_lines(s, comma, close) {
            s.clear(comma);
        } else {
            (comma..close).for_each(|i| s.clear(i));
        }
    }
    s.clear_empty_tokens();
    !ends.is_empty()
}
