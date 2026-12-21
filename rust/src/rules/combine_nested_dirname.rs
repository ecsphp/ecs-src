use crate::calls::{block_end, called_as, clear_space_next_to, is_global_call, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns "dirname(dirname($a))" into "dirname($a, 2)".
pub struct CombineNestedDirname;

impl Fixer for CombineNestedDirname {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\CombineNestedDirnameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/CombineNestedDirnameFixer.php")
    }

    fn priority(&self) -> i32 {
        35
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"dirname")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if called_as(s, b"dirname").is_empty() {
            return false;
        }
        let mut changed = false;
        let mut i = s.len();
        while i > 0 {
            i -= 1;
            let Some(call) = dirname_call(s, i, None) else {
                continue;
            };
            let mut calls = vec![call];
            // the calls around it, the innermost first
            while let Some(outer) = calls.last().and_then(|inner| outer_call(s, inner)) {
                calls.push(outer);
            }
            if let Some(outer) = calls.pop() {
                i = outer.tokens[0];
                if !calls.is_empty() {
                    combine(s, &calls, &outer);
                    changed = true;
                }
            }
        }
        changed
    }
}

struct Call {
    /// The tokens to drop when the call moves into the outer one
    tokens: Vec<usize>,
    levels: u64,
    close: usize,
    /// The number of levels, if the call has one
    second_argument: Option<usize>,
}

fn outer_call(s: &Stream, inner: &Call) -> Option<Call> {
    let open = s
        .prev_meaningful(inner.tokens[0])
        .filter(|&p| s.is_punct(Some(p), b"("))?;
    dirname_call(s, s.prev_meaningful(open)?, Some(inner.close))
}

/// The dirname() call whose name is at i. Its first argument ends at
/// first_argument_end, if that is known.
fn dirname_call(s: &Stream, i: usize, first_argument_end: Option<usize>) -> Option<Call> {
    if !s.at(i).value.eq_ignore_ascii_case(b"dirname") || !is_global_call(s, i) {
        return None;
    }
    let mut tokens: Vec<usize> = s
        .prev_meaningful(i)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
        .into_iter()
        .collect();
    let open = s.next_meaningful(i)?;
    tokens.extend([i, open]);
    let mut next = s.next_meaningful(first_argument_end.unwrap_or(open))?;
    if first_argument_end.is_none() {
        if s.is_punct(Some(next), b")") {
            return None;
        }
        while !s.is_any_punct(Some(next), &[b",", b")"]) {
            next = s.next_meaningful(block_end(s, next).unwrap_or(next))?;
        }
    }
    tokens.push(next);
    if s.is_punct(Some(next), b",") {
        next = s.next_meaningful(next)?;
        tokens.push(next);
    }
    if s.is_punct(Some(next), b")") {
        return Some(Call {
            tokens,
            levels: 1,
            close: next,
            second_argument: None,
        });
    }
    // blink reads 0x2 as 0 and 1_0 as 1
    let v = &s.at(next).value;
    let is_decimal = s.kind(next) == Kind::Number && v.iter().all(u8::is_ascii_digit);
    if !is_decimal || (v.len() > 1 && v[0] == b'0') {
        return None;
    }
    let levels = String::from_utf8_lossy(v).parse().ok()?;
    let second_argument = Some(next);
    next = s.next_meaningful(next)?;
    if s.is_punct(Some(next), b",") {
        tokens.push(next);
        next = s.next_meaningful(next)?;
    }
    tokens.push(next);
    s.is_punct(Some(next), b")").then_some(Call {
        tokens,
        levels,
        close: next,
        second_argument,
    })
}

fn combine(s: &mut Stream, inner: &[Call], outer: &Call) {
    let mut levels = outer.levels;
    for call in inner {
        levels = levels.saturating_add(call.levels);
        for &i in &call.tokens {
            clear_space_next_to(s, i, false);
            s.clear_and_merge_space(i);
        }
    }
    let levels = Token::new(Kind::Number, levels.to_string());
    if let Some(argument) = outer.second_argument {
        s.set(argument, levels);
        return;
    }
    let mut tokens = vec![levels];
    if !s.is_punct(s.prev_meaningful(outer.close), b",") {
        tokens = vec![punct(b","), space(), tokens.remove(0)];
    }
    s.insert_slice_at(outer.close, tokens);
}
