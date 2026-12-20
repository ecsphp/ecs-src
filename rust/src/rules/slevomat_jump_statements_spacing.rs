use crate::control_spacing::space_lines;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::token::Kind;

const ASSIGNMENTS: &[&[u8]] = &[
    b"=", b"&=", b"|=", b".=", b"/=", b"-=", b"**=", b"%=", b"*=", b"+=", b"^=", b"=>", b"<<=",
    b">>=", b"??=",
];

/// Puts a blank line around return, throw, break, ..., but none at the edges of a block.
pub struct JumpStatementsSpacing;

impl Fixer for JumpStatementsSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/JumpStatementsSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const JUMPS: &[&[u8]] = &[b"goto", b"break", b"continue", b"return", b"throw"];
        space_lines(s, |lines, i| {
            let s = lines.s;
            // "yield from" is one token
            let is_yield = |j: &usize| {
                let word = s.at(*j).value.get(..5);
                s.kind(*j) == Kind::Keyword
                    && word.is_some_and(|w| w.eq_ignore_ascii_case(b"yield"))
            };
            let is_jump = s.is_any_keyword(Some(i), JUMPS) && !lines.is_throw_expression(i);
            if !is_jump && !is_yield(&i) {
                return;
            }
            let (mut is_after_yield, mut is_before_yield) = (false, false);
            if is_yield(&i) {
                if is_part_of_expression(s, i) {
                    return;
                }
                // yields in lines of their own can stay together
                let previous = (0..i).rev().find(is_yield);
                let next = (i + 1..s.len()).find(is_yield);
                is_after_yield = previous.is_some_and(|p| breaks_between(s, p, i) == 1);
                is_before_yield = next.is_some_and(|n| breaks_between(s, i, n) == 1);
            }
            if !is_after_yield {
                lines.check_before(i);
            }
            if !is_before_yield {
                lines.check_after(i);
            }
        })
    }
}

/// The yield at i is returned, assigned or inside of parentheses.
fn is_part_of_expression(s: &Stream, i: usize) -> bool {
    let before = s.prev_meaningful(i);
    if s.is_any_punct(before, ASSIGNMENTS) || s.is_keyword(before, b"return") {
        return true;
    }
    let mut depth = 0;
    (0..i).rev().any(|j| {
        depth += i32::from(s.is_punct(Some(j), b")")) - i32::from(s.is_punct(Some(j), b"("));
        depth < 0
    })
}
