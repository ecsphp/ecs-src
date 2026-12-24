use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;

/// Sets the spaces after "...", none unless set: "... $a" -> "...$a".
#[derive(Clone, Copy, Default)]
pub struct SpreadOperatorSpacing {
    pub spaces: usize,
}

impl Fixer for SpreadOperatorSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Operators/SpreadOperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let spaces = config_int(options, "spacesCountAfterOperator", self.spaces as i64);
        Some(Box::new(SpreadOperatorSpacing {
            spaces: spaces.max(0) as usize,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.spaces > 0 {
            let spreads = |s: &Stream| -> Vec<usize> {
                let is_spread = |i: &usize| s.is_punct(Some(*i), b"...");
                code_tokens(s).into_iter().filter(is_spread).collect()
            };
            return fix_found(s, spreads, |f, i| set_spaces_after(f, i, self.spaces));
        }
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.is_punct(Some(i), b"...")
                && s.next_non_whitespace(i).is_some_and(|next| next > i + 1)
            {
                s.clear(i + 1);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// Runs process, pass after pass as PHP_CodeSniffer does, on its tokens that
/// start where the tokens that find takes from the stream of the same text do.
pub(super) fn fix_found(
    s: &mut Stream,
    find: impl Fn(&Stream) -> Vec<usize>,
    process: impl Fn(&PhpcsFixer, usize),
) -> bool {
    fix_file(s, |f| {
        let stream = Stream::from_source(&f.src);
        let mut starts = Vec::with_capacity(stream.len());
        let mut at = 0;
        for t in stream.tokens() {
            starts.push(at);
            at += t.value.len();
        }
        let mut found: Vec<usize> = find(&stream).into_iter().map(|i| starts[i]).collect();
        found.sort_unstable();
        for i in 0..f.len() {
            if found.binary_search(&f.start(i)).is_ok() {
                process(f, i);
            }
        }
    })
}

/// Slevomat's check of the spaces after the token at i, which counts a tab as
/// the columns it takes.
pub(super) fn set_spaces_after(f: &PhpcsFixer, i: usize, spaces: usize) {
    let Some(after) = f.next_non_space(i + 1) else {
        return;
    };
    if f.content_of(i + 1..after).len() == spaces {
        return;
    }
    f.changeset(|| {
        f.add(i, &vec![b' '; spaces]);
        f.remove(i + 1..after);
    });
}
