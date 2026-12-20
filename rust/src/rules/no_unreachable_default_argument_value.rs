use crate::calls::arguments;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes default values of parameters that stand before a required one.
pub struct NoUnreachableDefaultArgumentValue;

impl Fixer for NoUnreachableDefaultArgumentValue {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NoUnreachableDefaultArgumentValueFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NoUnreachableDefaultArgumentValueFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
                continue;
            }
            let list = parameter_list(s, i).and_then(|open| Some((open, s.match_forward(open)?)));
            let Some((open, close)) = list else {
                continue;
            };
            let mut is_required_after = false;
            for &(start, end) in arguments(s, open, close).iter().rev() {
                let Some(name) = (start..=end).find(|&j| s.kind(j) == Kind::Variable) else {
                    continue;
                };
                if s.is_punct(s.prev_meaningful(name), b"...") {
                    continue;
                }
                let equals = s
                    .next_meaningful(name)
                    .filter(|&j| j <= end && s.is_punct(Some(j), b"="));
                let Some(equals) = equals else {
                    is_required_after = true;
                    continue;
                };
                if is_required_after && !makes_nullable(s, start, name, equals, end) {
                    remove_default(s, equals, end);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// The "(" of the function; an imported function has none.
fn parameter_list(s: &Stream, i: usize) -> Option<usize> {
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    if !s.is_punct(Some(open), b"(") {
        open = s.next_meaningful(open)?;
    }
    Some(open).filter(|&open| s.is_punct(Some(open), b"("))
}

/// "A $a = null" also accepts null, unlike "A $a".
fn makes_nullable(s: &Stream, start: usize, name: usize, equals: usize, end: usize) -> bool {
    let is_null =
        |i: usize| s.kind(i) == Kind::Ident && s.at(i).value.eq_ignore_ascii_case(b"null");
    let mut default = (equals + 1..=end).filter(|&i| !s.at(i).is_trivia());
    let is_null_default = default.next().is_some_and(is_null) && default.next().is_none();
    let is_type = |&i: &usize| !s.at(i).is_trivia() && !s.is_any_punct(Some(i), &[b"&", b"..."]);
    let has_type = (start..name).any(|i| is_type(&i));
    let is_nullable = (start..name).any(|i| is_null(i) || s.is_punct(Some(i), b"?"));
    is_null_default && has_type && !is_nullable
}

fn remove_default(s: &mut Stream, equals: usize, end: usize) {
    let last = s.prev_meaningful(end + 1).unwrap_or(end);
    s.replace_range(equals, last, Vec::new());
    let is_after_comment = s
        .prev_non_whitespace(equals)
        .is_some_and(|p| s.kind(p) == Kind::Comment);
    if s.kind(equals - 1) == Kind::Whitespace && !is_after_comment {
        s.remove_at(equals - 1);
    }
}
