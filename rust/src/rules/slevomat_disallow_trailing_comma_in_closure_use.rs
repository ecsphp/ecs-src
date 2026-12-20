use super::slevomat_disallow_trailing_comma_in_call::remove_commas;
use super::slevomat_require_trailing_comma_in_declaration::parameter_list;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Removes the comma after the last variable of a closure "use".
pub struct DisallowTrailingCommaInClosureUse;

impl Fixer for DisallowTrailingCommaInClosureUse {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInClosureUseSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/DisallowTrailingCommaInClosureUseSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let ends = code_tokens(s)
            .into_iter()
            .filter_map(|i| parameter_list(s, i))
            .filter_map(|(_, close)| use_end(s, close))
            .filter_map(|close| Some((s.prev_non_whitespace(close)?, close)))
            .collect();
        remove_commas(s, ends)
    }
}

/// The ")" of the "use" after the parameters that end at close.
fn use_end(s: &Stream, close: usize) -> Option<usize> {
    let word = s.next_meaningful(close);
    let open = s.next_meaningful(word.filter(|_| s.is_keyword(word, b"use"))?);
    s.match_forward(open.filter(|_| s.is_punct(open, b"("))?)
}
