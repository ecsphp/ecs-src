use crate::array_items::{break_items, constructor_parameters, has_promoted, top_level};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts each parameter of a constructor without promoted ones on its own line, from 4 on.
pub struct StandaloneLinePlainConstructorParam;

impl Fixer for StandaloneLinePlainConstructorParam {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePlainConstructorParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/StandaloneLinePlainConstructorParamFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const MIN_COUNT: usize = 4;
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let Some((open, close)) = constructor_parameters(s, i) else {
                continue;
            };
            let count = top_level(s, open, close)
                .filter(|&i| s.kind(i) == Kind::Variable)
                .count();
            if count >= MIN_COUNT && !has_promoted(s, open, close) {
                changed |= break_items(s, open, close);
            }
        }
        changed
    }
}
