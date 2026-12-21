use crate::calls::{
    block_end, called_as, is_global_call, is_name, is_namespace_operator, is_spread, punct, relex,
    space,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "array_push($a, $b);" into "$a[] = $b;".
pub struct ArrayPush;

impl Fixer for ArrayPush {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\ArrayPushFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/ArrayPushFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"array_push")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in called_as(s, b"array_push").into_iter().rev() {
            if !is_global_call(s, i) {
                continue;
            }
            let Some((open, comma, close)) = single_push(s, i) else {
                continue;
            };
            s.clear_and_merge_space(close);
            s.clear_and_merge_space(comma);
            s.insert_slice_at(comma, vec![punct(b"["), punct(b"]"), space(), punct(b"=")]);
            s.clear_and_merge_space(open);
            s.clear_and_merge_space(i);
            if let Some(slash) = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\")) {
                s.clear_and_merge_space(slash);
            }
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "(", "," and ")" when the call is a statement that pushes one value.
fn single_push(s: &Stream, i: usize) -> Option<(usize, usize, usize)> {
    let mut before = s.prev_meaningful(i)?;
    if s.is_punct(Some(before), b"\\") {
        before = s.prev_meaningful(before)?;
    }
    let starts_statement = s.is_any_punct(Some(before), &[b";", b"{", b"}", b")"])
        || (s.kind(before) == Kind::OpenTag && s.at(before).value != b"<?=");
    let open = s.next_meaningful(i)?;
    let close = s.match_forward(open)?;
    let ends_statement = s
        .next_meaningful(close)
        .is_none_or(|n| s.is_punct(Some(n), b";") || s.kind(n) == Kind::CloseTag);
    let comma = s.next_meaningful(variable_end(s, open)?)?;
    let is_single = starts_statement
        && ends_statement
        && s.is_punct(Some(comma), b",")
        && is_last_argument(s, s.next_meaningful(comma)?, close);
    is_single.then_some((open, comma, close))
}

/// The end of the variable after the token at i.
fn variable_end(s: &Stream, mut i: usize) -> Option<usize> {
    let mut next = s.next_meaningful(i)?;
    while is_variable_part(s, next) {
        i = block_end(s, next).unwrap_or(next);
        next = s.next_meaningful(i)?;
    }
    if s.is_punct(Some(next), b"->") {
        return variable_end(s, next);
    }
    if s.is_punct(Some(next), b"::") {
        return variable_end(s, s.next_meaningful(next)?);
    }
    Some(i)
}

fn is_variable_part(s: &Stream, i: usize) -> bool {
    let at = Some(i);
    let previous = s.prev_meaningful(i);
    let follows_dollar = previous.is_some_and(|p| s.at(p).is(Kind::Variable, b"$"));
    match s.kind(i) {
        Kind::Variable => true,
        Kind::Ident => is_name(s, i),
        Kind::Keyword => s.is_keyword(at, b"static") || is_namespace_operator(s, i),
        Kind::Punct => match s.at(i).value.as_slice() {
            b"\\" => true,
            b"[" => s.is_offset_open(i),
            b"(" => !s.is_cast_paren(i) && !is_instantiation(s, i),
            b"{" => follows_dollar || s.is_any_punct(previous, &[b"->", b"?->"]),
            _ => false,
        },
        _ => false,
    }
}

/// "(new Foo)", but not "foo(new Foo)"
fn is_instantiation(s: &Stream, open: usize) -> bool {
    s.is_keyword(s.next_meaningful(open), b"new")
        && !s.prev_meaningful(open).is_some_and(|p| {
            is_name(s, p)
                || (s.kind(p) == Kind::Variable && s.at(p).value != b"$")
                || s.is_punct(Some(p), b"]")
                || s.is_keyword(Some(p), b"static")
        })
}

fn is_last_argument(s: &Stream, start: usize, close: usize) -> bool {
    if is_spread(s, start) {
        return false;
    }
    let mut i = start;
    while i < close {
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if s.is_punct(Some(i), b",")
            || s.is_any_keyword(Some(i), &[b"yield", b"and", b"or", b"xor"])
        {
            return false;
        }
        i += 1;
    }
    true
}
