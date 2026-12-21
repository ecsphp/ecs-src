use crate::calls::{
    block_end, called_as, clear_space_next_to, ident, is_global_call, is_spread, punct, space,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "is_null($a)" into "null === $a".
pub struct IsNull;

impl Fixer for IsNull {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\IsNullFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/IsNullFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"is_null")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if called_as(s, b"is_null").is_empty() {
            return false;
        }
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.at(i).value.eq_ignore_ascii_case(b"is_null") && is_global_call(s, i) {
                changed |= fix_call(s, i);
            }
            i += 1;
        }
        changed
    }
}

fn fix_call(s: &mut Stream, name: usize) -> bool {
    let open = s.next_meaningful(name);
    let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?))) else {
        return false;
    };
    let Some(first) = s
        .next_meaningful(open)
        .filter(|&first| first != close && !is_spread(s, first))
    else {
        return false;
    };
    if let Some(colon) = s
        .next_meaningful(first)
        .filter(|&n| s.is_named_argument_colon(n))
    {
        if s.at(first).value != b"value" {
            return false;
        }
        s.clear_and_merge_space(colon);
        s.clear_and_merge_space(first);
        clear_space_next_to(s, open, true);
    }

    let mut before = s.prev_meaningful(name);
    if let Some(slash) = before.filter(|&p| s.is_punct(Some(p), b"\\")) {
        clear_space_next_to(s, slash, true);
        s.clear(slash);
        before = s.prev_meaningful(slash);
    }
    let negation = before.filter(|&p| s.is_punct(Some(p), b"!"));
    if let Some(negation) = negation {
        clear_space_next_to(s, negation, true);
        s.clear(negation);
        before = s.prev_meaningful(negation);
    }
    let is_wrapped = binds_stronger(s, before)
        || binds_stronger(s, s.next_meaningful(close))
        || (s.is_punct(before, b")")
            && before
                .and_then(|p| s.match_backward(p))
                .is_some_and(|p| s.is_cast_paren(p)));

    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        s.clear_and_merge_space(comma);
    }
    if !needs_parentheses(s, open, close) {
        clear_space_next_to(s, close, false);
        s.clear(close);
        clear_space_next_to(s, open, false);
        clear_space_next_to(s, open, true);
        s.clear(open);
    }
    let operator: &[u8] = if negation.is_some() { b"!==" } else { b"===" };
    let mut tokens = vec![ident(b"null"), space(), punct(operator), space()];
    if is_wrapped {
        s.insert_at(close + 1, punct(b")"));
        tokens.insert(0, punct(b"("));
    }
    s.replace_range(name, name, tokens);
    true
}

/// The operator at i would take a part of "null === $a".
fn binds_stronger(s: &Stream, i: Option<usize>) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"==", b"!=", b"<>", b"===", b"!==", b"<=>", b"<", b"<=", b">", b">=", b".", b"+", b"-",
        b"*", b"/", b"%", b"**", b"<<", b">>", b"!", b"~", b"@",
    ];
    s.is_any_punct(i, OPERATORS) || s.is_keyword(i, b"instanceof")
}

/// The argument has an operator that binds less than "===".
fn needs_parentheses(s: &Stream, open: usize, close: usize) -> bool {
    let anywhere: &[&[u8]] = &[b"?", b"?:", b"=", b"??"];
    if (open..close).any(|i| s.is_any_punct(Some(i), anywhere)) {
        return true;
    }
    let mut i = open + 1;
    while i < close {
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if s.is_any_punct(
            Some(i),
            &[
                b"&&", b"||", b"|", b"^", b"==", b"!=", b"<>", b"===", b"!==", b"<=>",
            ],
        ) || (s.kind(i) == Kind::Punct
            && s.at(i).value.len() > 1
            && s.at(i).value.ends_with(b"="))
            || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor", b"yield"])
            || (s.is_punct(Some(i), b"&") && s.prev_meaningful(i) != Some(open))
        {
            return true;
        }
        i += 1;
    }
    false
}
