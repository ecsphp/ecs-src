use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Converts "list($a, $b) = $c" to "[$a, $b] = $c".
pub struct ShortList;

impl Fixer for ShortList {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\ShortListSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/ShortListSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"list")
                && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
                && let Some(close) = s.match_forward(open)
            {
                s.set_value(close, b"]");
                s.set_value(open, b"[");
                s.replace_range(i, open - 1, Vec::new());
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
