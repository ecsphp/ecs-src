use crate::calls::{
    arguments, called_as, is_constant_string, is_global_call, is_spread, unwrap_call,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Unwraps sprintf() calls that format nothing.
pub struct NoUselessSprintf;

impl Fixer for NoUselessSprintf {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NoUselessSprintfFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NoUselessSprintfFixer.php")
    }

    fn priority(&self) -> i32 {
        42
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"sprintf")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in called_as(s, b"sprintf").into_iter().rev() {
            if let Some((open, close)) = plain_format_call(s, i) {
                unwrap_call(s, i, open, close);
                changed = true;
            }
        }
        changed
    }
}

/// The parentheses of the call at i when its only argument is a format that can
/// stand alone.
pub(crate) fn plain_format_call(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !is_global_call(s, i) {
        return None;
    }
    let open = s.next_meaningful(i)?;
    let format = s.next_meaningful(open)?;
    let close = s.match_forward(open)?;
    if is_spread(s, format) || arguments(s, open, close).len() != 1 {
        return None;
    }
    // blink writes "100%%" without the call
    let formats =
        |j: usize| s.kind(j) == Kind::String && s.at(j).value.windows(2).any(|v| v == b"%%");
    if (open..close).any(formats) || has_other_precedence(s, i, open, close) {
        return None;
    }
    Some((open, close))
}

/// An operator next to the call would bind to a part of the argument, like in
/// "sprintf($a ? 'b' : 'c') . 'd'".
fn has_other_precedence(s: &Stream, name: usize, open: usize, close: usize) -> bool {
    let is_single = |i: usize| s.is_any_punct(s.next_meaningful(i), &[b")", b","]);
    if s.next_meaningful(open).is_some_and(|first| {
        (s.kind(first) == Kind::Variable || is_constant_string(s.at(first))) && is_single(first)
    }) {
        return false;
    }
    let mut before = s.prev_meaningful(name);
    if s.is_punct(before, b"\\") {
        before = before.and_then(|slash| s.prev_meaningful(slash));
    }
    let after = s.next_meaningful(close);
    let is_open = |i: Option<usize>| {
        i.is_some_and(|i| s.kind(i) != Kind::Punct)
            || s.is_any_punct(
                i,
                &[b"(", b")", b"[", b"]", b"{", b"}", b",", b";", b"=", b"=>"],
            )
    };
    let is_middle = s.is_punct(before, b"?") && s.is_punct(after, b":");
    let is_assigned = s.is_any_punct(before, &[b".=", b"+=", b"??="]) && is_open(after);
    after.is_some() && !(is_middle || is_assigned || (is_open(before) && is_open(after)))
}
