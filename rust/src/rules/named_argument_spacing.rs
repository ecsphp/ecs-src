use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Formats the name of an argument: "foo(a : 1)" -> "foo(a: 1)".
pub struct NamedArgumentSpacing;

impl Fixer for NamedArgumentSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\NamedArgumentSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/NamedArgumentSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            let Some(name) = s
                .prev_meaningful(i)
                .filter(|_| s.is_named_argument_colon(i))
            else {
                continue;
            };
            changed |= set_space_after(s, i, b" ") || name + 1 < i;
            for j in name + 1..i {
                s.clear(j);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
