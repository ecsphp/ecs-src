use super::short_operator::shorten;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Shortens "$a = $a ?? $b;" to "$a ??= $b;".
pub struct AssignNullCoalescingToCoalesceEqual;

impl Fixer for AssignNullCoalescingToCoalesceEqual {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\AssignNullCoalescingToCoalesceEqualFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/AssignNullCoalescingToCoalesceEqualFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        shorten(s, |s, i| {
            s.is_punct(Some(i), b"??") && {
                // "?? $b ? $c : $d"
                let next = (i + 1..s.len()).find(|&j| {
                    s.is_any_punct(Some(j), &[b"?", b";"]) || s.kind(j) == Kind::CloseTag
                });
                !s.is_punct(next, b"?")
            }
        })
    }
}
