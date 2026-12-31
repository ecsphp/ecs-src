use super::space_after_cast_sniff::put_space_after;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_options::{flag, size};
use crate::stream::Stream;

/// Removes the space after the spread operator: "... $a" to "...$a".
#[derive(Clone, Copy, Default)]
pub struct SpreadOperatorSpacingAfter {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

impl Fixer for SpreadOperatorSpacingAfter {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfterSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/SpreadOperatorSpacingAfterSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            spacing: size(options, "spacing", self.spacing),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            // the "..." of "foo(... )" stays as it is
            if s.is_punct(Some(i), b"...") && !s.is_punct(s.next_meaningful(i), b")") {
                changed |= put_space_after(s, i, self.spacing, self.ignore_newlines);
            }
            i += 1;
        }
        changed
    }
}
