use crate::calls::{
    arguments, block_end, called_as, is_global_call, is_name, is_spread, punct, relex,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::words::clear_parenthesis;

/// Compares with an empty string instead of a length:
/// "strlen($a) === 0" -> "$a === ''".
pub struct StringLengthToEmpty;

impl Fixer for StringLengthToEmpty {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\StringLengthToEmptyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/StringLengthToEmptyFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"strlen")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for &name in called_as(s, b"strlen").iter().rev() {
            changed |= is_global_call(s, name) && fix_call(s, name);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_call(s: &mut Stream, name: usize) -> bool {
    let open = s.next_meaningful(name);
    let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?))) else {
        return false;
    };
    if arguments(s, open, close).len() != 1
        || s.next_meaningful(open).is_some_and(|first| {
            is_spread(s, first)
                || s.next_meaningful(first)
                    .is_some_and(|n| s.is_named_argument_colon(n))
        })
    {
        return false;
    }
    let mut prev = s.prev_meaningful(name);
    let slash = prev.filter(|&p| s.is_punct(Some(p), b"\\"));
    if let Some(slash) = slash {
        prev = s.prev_meaningful(slash);
    }
    let next = s.next_meaningful(close);
    let is_yoda = is_operator(s, prev);
    let (operator, beyond) = if is_yoda { (prev, next) } else { (next, prev) };
    let Some(operator) = operator.filter(|&i| is_operator(s, Some(i))) else {
        return false;
    };
    let step = |i: usize| {
        if is_yoda {
            s.prev_meaningful(i)
        } else {
            s.next_meaningful(i)
        }
    };
    let Some(number) = step(operator).filter(|&i| s.kind(i) == Kind::Number) else {
        return false;
    };
    let Some(is_empty) = means_empty(&s.at(operator).value, &s.at(number).value, is_yoda) else {
        return false;
    };
    if binds_stronger(s, beyond) || binds_stronger(s, step(number)) {
        return false;
    }

    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        s.clear_and_merge_space(comma);
    }
    let keeps_parentheses = needs_parentheses(s, open, close);
    s.set(number, Token::new(Kind::String, b"''"));
    let comparison: &[u8] = if is_empty { b"===" } else { b"!==" };
    s.set(operator, punct(comparison));
    if !keeps_parentheses {
        clear_parenthesis(s, close);
        s.clear_and_merge_space(open);
    }
    s.clear_and_merge_space(name);
    if let Some(slash) = slash {
        s.clear_and_merge_space(slash);
    }
    true
}

fn is_operator(s: &Stream, i: Option<usize>) -> bool {
    s.is_any_punct(i, &[b"===", b"!==", b"<=", b">=", b"<", b">"])
}

/// Whether the comparison of the length with the number is true for an empty
/// string only (Some(true)), or for all others (Some(false)).
fn means_empty(operator: &[u8], number: &[u8], is_yoda: bool) -> Option<bool> {
    let operator: &[u8] = match operator {
        b"<" if is_yoda => b">",
        b">" if is_yoda => b"<",
        b"<=" if is_yoda => b">=",
        b">=" if is_yoda => b"<=",
        _ => operator,
    };
    match (operator, number) {
        (b"===" | b"<=", b"0") | (b"<", b"1") => Some(true),
        (b"!==" | b">", b"0") | (b">=", b"1") => Some(false),
        _ => None,
    }
}

/// The token at i would take a part of the new comparison.
fn binds_stronger(s: &Stream, i: Option<usize>) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"**", b"<<", b">>", b"!", b"%", b"*", b"+", b"-", b".", b"/", b"~", b"?", b"==", b"!=",
        b"<>", b"===", b"!==", b"<=>", b"<", b"<=", b">", b">=",
    ];
    s.is_any_punct(i, OPERATORS)
        || s.is_keyword(i, b"instanceof")
        || i.and_then(|i| s.match_backward(i))
            .is_some_and(|open| s.is_cast_paren(open))
}

fn needs_parentheses(s: &Stream, open: usize, close: usize) -> bool {
    let mut i = open + 1;
    while i < close {
        let t = s.at(i);
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if !(t.is_trivia()
            || (t.kind == Kind::Variable && t.value != b"$")
            || (t.kind == Kind::Ident && is_name(s, i))
            || s.is_any_punct(Some(i), &[b"->", b"?->"]))
        {
            return true;
        }
        i += 1;
    }
    false
}
