use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Shortens "$a = $a ?? $b;" to "$a ??= $b;", for a lone variable and operand.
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
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if let Some(coalesce) = repeated_coalesce(s, i) {
                s.set_value(i, b"??=");
                s.replace_range(i + 1, coalesce, Vec::new());
                changed = true;
            }
        }
        changed
    }
}

/// The "??" when the "=" at i starts "= $a ?? $b;" after the same "$a".
fn repeated_coalesce(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_punct(Some(i), b"=") {
        return None;
    }
    let variable = s
        .prev_meaningful(i)
        .filter(|&p| s.kind(p) == Kind::Variable)?;
    if s.prev_meaningful(variable).is_some_and(|p| {
        matches!(
            s.at(p).value.as_slice(),
            b"->" | b"?->" | b"::" | b"$" | b"&"
        )
    }) {
        return None;
    }
    let repeated = s
        .next_meaningful(i)
        .filter(|&n| s.kind(n) == Kind::Variable && s.at(n).value == s.at(variable).value)?;
    let coalesce = s
        .next_meaningful(repeated)
        .filter(|&n| s.is_punct(Some(n), b"??"))?;
    let operand = s.next_meaningful(coalesce).filter(|&n| {
        matches!(
            s.kind(n),
            Kind::Variable | Kind::Number | Kind::String | Kind::Ident
        )
    })?;
    let ends = s.is_punct(s.next_meaningful(operand), b";");
    (ends && !s.has_comment(i, coalesce)).then_some(coalesce)
}
