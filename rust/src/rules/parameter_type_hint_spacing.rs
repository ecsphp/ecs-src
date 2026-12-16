use super::nullable_type_declaration_for_default_null_value::type_start;
use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space between the type and the name of a parameter: "? int  $a" -> "?int $a".
pub struct ParameterTypeHintSpacing;

impl Fixer for ParameterTypeHintSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ParameterTypeHintSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.kind(i) != Kind::Variable {
                continue;
            }
            let Some((start, end)) = parameter_type(s, i) else {
                continue;
            };
            changed |= set_space_after(s, end, b" ");
            if s.is_punct(Some(start), b"?") && s.kind(start + 1) == Kind::Whitespace {
                s.clear(start + 1);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The first and last token of the type before the variable at i.
pub(super) fn parameter_type(s: &Stream, i: usize) -> Option<(usize, usize)> {
    s.enclosing_parameter_list(i)?;
    let mut end = s.prev_meaningful(i)?;
    while s.is_any_punct(Some(end), &[b"&", b"..."]) {
        end = s.prev_meaningful(end)?;
    }
    Some((type_start(s, end)?, end))
}
