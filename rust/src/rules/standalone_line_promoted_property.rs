use crate::array_items::{break_items, constructor_parameters, has_promoted};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;

/// Puts each constructor parameter on its own line, when a constructor in the file has promoted ones.
pub struct StandaloneLinePromotedProperty;

impl Fixer for StandaloneLinePromotedProperty {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePromotedPropertyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/StandaloneLinePromotedPropertyFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let constructors: Vec<(usize, usize)> = (0..s.len())
            .filter_map(|i| constructor_parameters(s, i))
            .collect();
        if !constructors
            .iter()
            .any(|&(open, close)| has_promoted(s, open, close))
        {
            return false;
        }
        let mut changed = false;
        for &(open, close) in constructors.iter().rev() {
            changed |= break_items(s, open, close);
        }
        changed
    }
}
