use crate::calls::{arguments, called_as, is_global_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Drops the deprecated "case_insensitive" argument of define():
/// "define('A', 1, true)" -> "define('A', 1)".
#[derive(Default)]
pub struct DefineCall {}

impl Fixer for DefineCall {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\DefineCallFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/DefineCallFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for name in called_as(s, b"define") {
            if is_global_call(s, name)
                && let Some((start, end)) = removed_range(s, name)
            {
                (start..=end).for_each(|i| s.clear(i));
                changed = true;
            }
        }
        changed
    }
}

/// The tokens of the argument, with the comma next to it.
fn removed_range(s: &Stream, name: usize) -> Option<(usize, usize)> {
    let open = s.next_meaningful(name)?;
    let arguments = arguments(s, open, s.match_forward(open)?);
    let &[_, _, last] = arguments.as_slice() else {
        return None;
    };
    for (start, end_with_comments) in arguments {
        let is_last = start == last.0;
        let end = s.prev_meaningful(end_with_comments + 1)?;
        if !is_boolean_case_insensitive(s, start, end, is_last) {
            continue;
        }
        let (from, to, comments_end) = if is_last {
            let comma = s.prev_meaningful(start)?;
            (s.prev_meaningful(comma)? + 1, end, end_with_comments)
        } else {
            let comma = s.next_meaningful(end)?;
            let to = s.next_meaningful(comma)? - 1;
            (s.next_meaningful(start - 1)?, to, to)
        };
        return (!s.has_comment(from.min(start), comments_end)).then_some((from, to));
    }
    None
}

fn is_boolean_case_insensitive(s: &Stream, start: usize, end: usize, is_last: bool) -> bool {
    let mut value = s.next_meaningful(start - 1);
    let colon = value.and_then(|name| s.next_meaningful(name));
    if colon.is_some_and(|colon| s.is_named_argument_colon(colon)) {
        if !value.is_some_and(|name| s.at(name).value == b"case_insensitive") {
            return false;
        }
        value = colon.and_then(|colon| s.next_meaningful(colon));
    } else if !is_last {
        return false;
    }
    if s.is_punct(value, b"\\") {
        value = value.and_then(|slash| s.next_meaningful(slash));
    }
    value.is_some_and(|value| {
        let t = s.at(value);
        t.kind == Kind::Ident
            && (t.value.eq_ignore_ascii_case(b"false") || t.value.eq_ignore_ascii_case(b"true"))
            && s.next_meaningful(value).is_some_and(|next| next > end)
    })
}
