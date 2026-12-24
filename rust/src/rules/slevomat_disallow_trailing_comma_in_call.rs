use super::slevomat_require_trailing_comma_in_call::{opens_call, spans_lines};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::stream::Stream;

/// Removes the comma after the last argument of a call, with only_single_line
/// only in a call on one line.
#[derive(Clone, Copy, Default)]
pub struct DisallowTrailingCommaInCall {
    pub only_single_line: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("onlySingleLine").and_then(Value::as_bool) {
            rule.only_single_line = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let found: Vec<(usize, usize, usize)> = code_tokens(s)
            .into_iter()
            .filter(|&open| s.is_punct(Some(open), b"(") && opens_call(s, open))
            .filter_map(|open| Some((open, s.match_forward(open)?)))
            .filter_map(|(open, close)| Some((open, s.prev_meaningful(close)?, close)))
            .collect();
        remove_commas(s, found, self.only_single_line)
    }
}

/// Takes the "(", what can be the comma and the ")" after it.
pub(super) fn remove_commas(
    s: &mut Stream,
    mut ends: Vec<(usize, usize, usize)>,
    only_single_line: bool,
) -> bool {
    ends.retain(|&(open, last, close)| {
        s.is_punct(Some(last), b",") && !(only_single_line && spans_lines(s, open, close))
    });
    for &(_, comma, close) in &ends {
        if spans_lines(s, comma, close) {
            s.clear(comma);
        } else {
            (comma..close).for_each(|i| s.clear(i));
        }
    }
    s.clear_empty_tokens();
    !ends.is_empty()
}
