use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::{body_end, condition};
use crate::stream::Stream;

/// "continue" in a switch means "break", so it says so.
pub struct DisallowContinueWithoutIntegerOperandInSwitch;

impl Fixer for DisallowContinueWithoutIntegerOperandInSwitch {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowContinueWithoutIntegerOperandInSwitchSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/DisallowContinueWithoutIntegerOperandInSwitchSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"continue")
                && s.is_punct(s.next_meaningful(i), b";")
                && belongs_to_switch(s, i)
            {
                s.set_value(i, b"break");
                changed = true;
            }
        }
        changed
    }
}

const LOOPS: &[&[u8]] = &[b"for", b"foreach", b"while"];

/// Only for a "continue" that is no part of another statement in the switch,
/// as that one could be a loop.
fn belongs_to_switch(s: &Stream, i: usize) -> bool {
    let mut start = i;
    loop {
        let prev = s.prev_meaningful(start);
        if s.is_any_punct(prev, &[b";", b"{", b"}", b":"]) {
            break;
        }
        // "if (...) continue;"
        let Some(owner) = prev
            .filter(|_| s.is_punct(prev, b")"))
            .and_then(|close| s.match_backward(close))
            .and_then(|open| s.prev_meaningful(open))
            .filter(|&owner| s.is_keyword(Some(owner), b"if"))
        else {
            return false;
        };
        start = owner;
    }
    let holds = |j: usize| {
        s.is_any_keyword(Some(j), LOOPS)
            || s.is_any_keyword(Some(j), &[b"if", b"elseif", b"switch"])
    };
    let Some(owner) = (0..start).rev().find(|&j| {
        holds(j)
            && condition(s, j).is_some_and(|(_, close)| close < i)
            && body_end(s, j).is_some_and(|end| end > i)
    }) else {
        return false;
    };
    // a brace between them opens another body, like the one of an else
    let mut depth = 0;
    for j in (owner..start).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            depth -= 1;
        }
        if depth < 0 {
            return s.is_keyword(Some(owner), b"switch") && s.brace_owner(j) == Some(owner);
        }
    }
    s.is_keyword(Some(owner), b"switch")
}
