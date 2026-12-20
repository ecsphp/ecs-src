use crate::calls::arguments;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::signatures::parentheses;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes a default value that no call can use: "function a($b = 1, $c)" -> "function a($b, $c)".
pub struct UselessParameterDefaultValue;

impl Fixer for UselessParameterDefaultValue {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\UselessParameterDefaultValueSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/UselessParameterDefaultValueSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
                continue;
            }
            for (start, end) in useless_values(s, i).into_iter().rev() {
                s.replace_range(start, end, Vec::new());
                changed = true;
            }
        }
        changed
    }
}

/// What stands between the variable and the "," of such parameters.
fn useless_values(s: &Stream, function: usize) -> Vec<(usize, usize)> {
    let Some((open, close)) = parentheses(s, function) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut is_required_after = false;
    for (start, end) in arguments(s, open, close).into_iter().rev() {
        // the attributes have variables of no interest
        let mut from = start;
        while let Some(next) = (from..=end).find(|&j| !s.at(j).is_trivia())
            && let Some(attribute_end) = s.attribute_end(next)
        {
            from = attribute_end + 1;
        }
        let Some(variable) = (from..=end).find(|&j| s.kind(j) == Kind::Variable) else {
            continue;
        };
        let equals = s
            .next_meaningful(variable)
            .filter(|&n| n <= end && s.is_punct(Some(n), b"="));
        let Some(equals) = equals else {
            is_required_after = !s.is_punct(s.prev_meaningful(variable), b"...");
            continue;
        };
        // "= null" makes the type nullable
        let is_null = s
            .next_meaningful(equals)
            .is_some_and(|n| s.at(n).value.eq_ignore_ascii_case(b"null"));
        let is_nullable = (from..variable).any(|j| s.is_punct(Some(j), b"?"));
        if is_required_after && (!is_null || is_nullable) && !s.has_comment(variable, end) {
            out.push((variable + 1, end));
        }
    }
    out.reverse();
    out
}
