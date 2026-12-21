use crate::calls::{
    arguments, called, clear_space_next_to, is_constant_string, is_global_call, punct,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Calls callbacks directly: "call_user_func($a, 1)" -> "$a(1)".
pub struct RegularCallableCall;

impl Fixer for RegularCallableCall {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\RegularCallableCallFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/RegularCallableCallFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index()
            .has_any_word(&[b"call_user_func", b"call_user_func_array"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let calls = called(s, |name| {
            name.eq_ignore_ascii_case(b"call_user_func")
                || name.eq_ignore_ascii_case(b"call_user_func_array")
        });
        for i in calls.into_iter().rev() {
            if !is_global_call(s, i) {
                continue;
            }
            let takes_array = s.at(i).value.eq_ignore_ascii_case(b"call_user_func_array");
            if let Some((callback, start, end)) = callback(s, i) {
                replace_call(s, i, callback, start, end, takes_array);
                changed = true;
            }
        }
        changed
    }
}

/// What to call instead, and first and last token of the first argument.
fn callback(s: &Stream, name: usize) -> Option<(Vec<Token>, usize, usize)> {
    let open = s.next_meaningful(name)?;
    let arguments = arguments(s, open, s.match_forward(open)?);
    let (&(_, argument_end), others) = arguments.split_first()?;
    let start = s.next_meaningful(open)?;
    let in_parentheses = |start: usize, end: usize| {
        let mut tokens = vec![punct(b"(")];
        tokens.extend_from_slice(&s.tokens()[start..=end]);
        tokens.push(punct(b")"));
        tokens
    };
    let first = s.at(start);
    if is_constant_string(first) {
        let is_single = s.is_any_punct(s.next_meaningful(start), &[b",", b")"]);
        let tokens = is_single.then(|| name_tokens(&first.value))??;
        return Some((tokens, start, start));
    }
    let is_static = s.is_keyword(Some(start), b"static");
    let function = if is_static {
        s.next_meaningful(start)
    } else {
        Some(start)
    };
    if s.is_keyword(function, b"function") {
        let end = s.match_forward(s.next_punct(start, &[b"{"])?)?;
        return Some((in_parentheses(start, end), start, end));
    }
    if first.kind != Kind::Variable || first.value == b"$" {
        return None;
    }
    // another argument could change the variable before the call
    let is_used_again = others.iter().any(|&(from, to)| {
        s.tokens()[from..=to]
            .iter()
            .any(|t| t.is(Kind::Variable, &first.value))
    });
    if is_used_again {
        return None;
    }
    let tokens = if is_plain_variable(s, start, argument_end) {
        s.tokens()[start..=argument_end].to_vec()
    } else {
        in_parentheses(start, argument_end)
    };
    Some((tokens, start, argument_end))
}

/// The tokens of the function or static method that the string names.
fn name_tokens(v: &[u8]) -> Option<Vec<Token>> {
    if v.len() < 3 || !matches!(v[0], b'\'' | b'"') {
        return None;
    }
    let mut name = Vec::new();
    let mut rest = &v[1..v.len() - 1];
    while let Some((&c, after)) = rest.split_first() {
        let is_escaped = c == b'\\' && after.first() == Some(&b'\\');
        rest = &after[usize::from(is_escaped)..];
        name.push(c);
    }
    let is_name = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'\\' | b':' | 0x80..);
    if !name.iter().all(is_name) {
        return None;
    }
    let lexed = Stream::from_source(&[b"<?php ", name.as_slice()].concat());
    Some(lexed.tokens()[2..].to_vec())
}

/// "$a" or "$a['b']"
fn is_plain_variable(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start + 1;
    while i <= end {
        if s.is_punct(Some(i), b"[") {
            i = s.match_forward(i).unwrap_or(end);
        } else if !s.at(i).is_trivia() {
            return false;
        }
        i += 1;
    }
    true
}

fn replace_call(
    s: &mut Stream,
    name: usize,
    callback: Vec<Token>,
    start: usize,
    end: usize,
    takes_array: bool,
) {
    for i in start..=end {
        s.clear(i);
    }
    let comma = s
        .next_meaningful(end)
        .filter(|&n| s.is_punct(Some(n), b","));
    if let Some(comma) = comma {
        let array = s
            .next_meaningful(comma)
            .filter(|&n| takes_array && !s.is_punct(Some(n), b")"));
        if let Some(array) = array {
            s.insert_at(array, punct(b"..."));
        }
        s.clear(comma);
        clear_space_next_to(s, comma, true);
    }
    s.replace_range(name, name, callback);
    if let Some(slash) = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        s.clear_and_merge_space(slash);
    }
}
