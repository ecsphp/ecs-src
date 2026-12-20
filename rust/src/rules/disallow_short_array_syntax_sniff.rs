use super::trailing_array_comma::opens_short_array;
use crate::array_items::is_destructuring;
use crate::calls::{punct, relex};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::cast_close;
use crate::stream::Stream;

/// "[1, 2]" -> "array(1, 2)"
pub struct DisallowShortArraySyntaxSniff;

impl Fixer for DisallowShortArraySyntaxSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowShortArraySyntaxSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Arrays/DisallowShortArraySyntaxSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut pairs = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if opens_short_array(s, i)
                && !follows_cast(s, i)
                && let Some(close) = s.match_forward(i)
            {
                // "array($a) = $b" is no PHP
                if is_destructuring(s, i) {
                    i = close;
                } else {
                    pairs.push((i, close));
                }
            }
            i += 1;
        }
        for &(open, close) in &pairs {
            s.set(open, punct(b"array("));
            s.set(close, punct(b")"));
        }
        if !pairs.is_empty() {
            relex(s);
        }
        !pairs.is_empty()
    }
}

/// blink takes the ")" of "(object) [" for the end of an expression.
fn follows_cast(s: &Stream, i: usize) -> bool {
    let close = s.prev_meaningful(i);
    s.is_punct(close, b")")
        && close
            .and_then(|close| s.match_backward(close))
            .is_some_and(|open| cast_close(s, open) == close)
}
