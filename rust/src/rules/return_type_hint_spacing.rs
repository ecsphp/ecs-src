use super::return_type_declaration_sniff::return_type_colon;
use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Formats a return type as "): ?type".
pub struct ReturnTypeHintSpacing;

impl Fixer for ReturnTypeHintSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ReturnTypeHintSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            let Some(colon) = return_type_colon(s, i) else {
                continue;
            };
            let Some((close, start)) = s.prev_meaningful(colon).zip(s.next_meaningful(colon))
            else {
                continue;
            };
            if s.is_punct(Some(start), b"?") && s.kind(start + 1) == Kind::Whitespace {
                s.clear(start + 1);
                changed = true;
            }
            changed |= set_space_after(s, colon, b" ") || close + 1 < colon;
            for j in close + 1..colon {
                s.clear(j);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
