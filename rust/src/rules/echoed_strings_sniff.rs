use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Drops the parentheses around all that is echoed: "echo('a');" -> "echo 'a';". An
/// expression with an operator keeps them.
pub struct EchoedStringsSniff;

impl Fixer for EchoedStringsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\EchoedStringsSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Strings/EchoedStringsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if let Some((open, close)) = echoed_parentheses(s, i) {
                s.remove_at(close);
                s.remove_at(open);
                if s.kind(open - 1) != Kind::Whitespace {
                    s.insert_at(open, space());
                }
                changed = true;
            }
        }
        changed
    }
}

fn echoed_parentheses(s: &Stream, i: usize) -> Option<(usize, usize)> {
    const OPERATORS: &[&[u8]] = &[
        b"+", b"-", b"*", b"/", b"%", b"**", b"<=>", b"??", b"&", b"|", b"^", b"<<", b">>",
    ];
    if !s.is_keyword(Some(i), b"echo") {
        return None;
    }
    let open = s
        .next_non_whitespace(i)
        .filter(|&n| s.is_punct(Some(n), b"(") && !s.is_cast_paren(n))?;
    let close = s.match_forward(open)?;
    let end = s.next_non_whitespace(close)?;
    let ends_there = s.is_punct(Some(end), b";") || s.kind(end) == Kind::CloseTag;
    let is_simple = !(open..close).any(|j| s.is_any_punct(Some(j), OPERATORS));
    (ends_there && is_simple).then_some((open, close))
}
