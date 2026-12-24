use crate::calls::{arguments, find_call, is_constant_string};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::split_binary_prefix;

/// Orders the flags of fopen(), "t" and "b" last.
pub struct FopenFlagOrder;

impl Fixer for FopenFlagOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\FopenFlagOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/FopenFlagOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"fopen")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_modes(s, |mode| {
            let mut flags: Vec<&[u8]> = mode.chunk_by(|_, &next| next == b'+').collect();
            flags.sort_by_key(|&flag| (flag == b"b", flag == b"t", flag));
            flags.concat()
        })
    }
}

/// Rewrites the mode of each fopen() call that has a valid one.
pub(crate) fn fix_modes(s: &mut Stream, fix: impl Fn(&[u8]) -> Vec<u8>) -> bool {
    let mut changed = false;
    let mut from = 0;
    while let Some(call) = find_call(s, b"fopen", from, s.len()) {
        let Some(close) = call.close else {
            break;
        };
        from = call.open + 1;
        let arguments = arguments(s, call.open, close);
        if !(2..=4).contains(&arguments.len()) {
            continue;
        }
        let (start, end) = arguments[1];
        let mut tokens = (start..=end).filter(|&i| !s.at(i).is_trivia());
        let (Some(mode), None) = (tokens.next(), tokens.next()) else {
            continue;
        };
        if !is_constant_string(s.at(mode)) {
            continue;
        }
        let (prefix, v) = split_binary_prefix(&s.at(mode).value);
        let (quote, flags) = (&v[..1], &v[1..v.len() - 1]);
        if !is_valid(flags) {
            continue;
        }
        let fixed = [prefix, quote, &fix(flags), quote].concat();
        if fixed != s.at(mode).value {
            s.set_value(mode, fixed);
            changed = true;
        }
    }
    changed
}

/// Each flag is there once, with a "+" only where it has a meaning.
fn is_valid(mode: &[u8]) -> bool {
    !mode.is_empty()
        && mode.iter().enumerate().all(|(i, c)| {
            let before = &mode[..i];
            if *c == b'+' {
                before.last().is_some_and(|last| b"acrwx".contains(last))
            } else {
                b"abcertwx".contains(c) && !before.contains(c)
            }
        })
}
