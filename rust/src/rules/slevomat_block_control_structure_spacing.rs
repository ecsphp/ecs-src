use crate::control_spacing::space_lines;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Puts a blank line around if, for, switch, try, ..., but none at the edges of a block.
pub struct BlockControlStructureSpacing;

impl Fixer for BlockControlStructureSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/BlockControlStructureSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const STRUCTURES: &[&[u8]] = &[
            b"if", b"do", b"while", b"for", b"foreach", b"switch", b"try",
        ];
        space_lines(s, |lines, i| {
            let s = lines.s;
            if s.is_any_keyword(Some(i), STRUCTURES) && s.do_of_while(i).is_none()
                || lines.is_case(i)
            {
                lines.check_before(i);
                lines.check_after(i);
            }
        })
    }
}
