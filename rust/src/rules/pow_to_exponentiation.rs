use crate::calls::{
    arguments, block_end, find_call, is_constant_string, is_name, is_namespace_operator, is_spread,
    punct, relex,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "pow($a, $b)" into "$a ** $b".
pub struct PowToExponentiation;

impl Fixer for PowToExponentiation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\PowToExponentiationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/PowToExponentiationFixer.php")
    }

    fn priority(&self) -> i32 {
        32
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"pow")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut calls = Vec::new();
        let last = s.len().saturating_sub(6);
        let mut i = 1;
        while i < last {
            let Some(call) = find_call(s, b"pow", i, last) else {
                break;
            };
            i = call.open + 1;
            calls.push((call.name, call.open));
        }
        let mut changed = false;
        for (name, open) in calls.into_iter().rev() {
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            let arguments = arguments(s, open, close);
            if arguments.len() == 2 && !(open..close).any(|i| is_spread(s, i)) {
                replace_call(s, name, open, close, &arguments);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn replace_call(
    s: &mut Stream,
    name: usize,
    open: usize,
    close: usize,
    arguments: &[(usize, usize)],
) {
    if let Some(comma) = s.next_punct(arguments[0].1, &[b","]) {
        s.set(comma, punct(b"**"));
    }
    s.clear(close);
    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        s.clear(comma);
    }
    for &(start, end) in arguments.iter().rev() {
        if needs_parentheses(s, start, end) {
            s.insert_at(end + 1, punct(b")"));
            s.insert_at(start, punct(b"("));
        }
    }
    s.clear(open);
    s.clear_and_merge_space(name);
    if let Some(slash) = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        s.clear(slash);
    }
}

/// The argument is more than a variable, name, number, string or access to them.
fn needs_parentheses(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start;
    while i <= end {
        if is_simple(s, i) || s.at(i).value.is_empty() {
            i += 1;
            continue;
        }
        if s.is_cast_paren(i) {
            const NUMBERS: &[&[u8]] = &[b"int", b"integer", b"float", b"double", b"real"];
            let is_number = s.next_meaningful(i).is_some_and(|ty| {
                NUMBERS
                    .iter()
                    .any(|n| s.at(ty).value.eq_ignore_ascii_case(n))
            });
            match s.match_forward(i).filter(|_| is_number) {
                Some(close) => i = close,
                None => return true,
            }
        } else if let Some(close) = block_end(s, i) {
            i = close;
        } else if s.at(i).is(Kind::Variable, b"$") {
            // "${...}"
            match s.next_meaningful(i).and_then(|next| block_end(s, next)) {
                Some(close) => i = close,
                None => return true,
            }
        } else if !s.is_punct(Some(i), b"+") || s.prev_meaningful(i).is_some_and(|p| p >= start) {
            return true;
        }
        i += 1;
    }
    false
}

fn is_simple(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    match t.kind {
        Kind::Number | Kind::Whitespace | Kind::Comment | Kind::DocComment => true,
        Kind::Variable => t.value != b"$",
        Kind::Ident => is_name(s, i) || t.value.eq_ignore_ascii_case(b"__LINE__"),
        Kind::String => is_constant_string(t),
        Kind::Keyword => is_namespace_operator(s, i),
        Kind::Punct => s.is_any_punct(Some(i), &[b"++", b"--", b"\\", b"::", b"->", b"?->"]),
        _ => false,
    }
}
