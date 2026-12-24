use super::slevomat_block_control_structure_spacing::{is_listed, keywords};
use crate::control_spacing::{AROUND, AT_EDGE, space_lines};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let defaults = Options::default();
        let int = |key: &str, default: i64| sniff_properties::int(options, key, default);
        let options = Options {
            before: int("linesCountBefore", defaults.before),
            before_first: int("linesCountBeforeFirst", defaults.before_first),
            after: int("linesCountAfter", defaults.after),
            after_last: int("linesCountAfterLast", defaults.after_last),
            before_first_in_case: int(
                "linesCountBeforeWhenFirstInCaseOrDefault",
                defaults.before_first_in_case,
            ),
            after_last_in_case: int(
                "linesCountAfterWhenLastInCaseOrDefault",
                defaults.after_last_in_case,
            ),
            after_last_in_last_case: int(
                "linesCountAfterWhenLastInLastCaseOrDefault",
                defaults.after_last_in_last_case,
            ),
            allows_yield_stacking: sniff_properties::bool(
                options,
                "allowSingleLineYieldStacking",
                defaults.allows_yield_stacking,
            ),
            statements: keywords(options, "jumpStatements"),
        };
        with_options(JumpStatementsSpacing, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

struct Options {
    before: i64,
    before_first: i64,
    after: i64,
    after_last: i64,
    /// The counts in a case are negative when unset.
    before_first_in_case: i64,
    after_last_in_case: i64,
    after_last_in_last_case: i64,
    /// Yields in lines of their own can stay together.
    allows_yield_stacking: bool,
    /// The keywords to look at, "yield_from" for "yield from"; all of them
    /// when there are none.
    statements: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            before: AROUND,
            before_first: AT_EDGE,
            after: AROUND,
            after_last: AT_EDGE,
            before_first_in_case: -1,
            after_last_in_case: -1,
            after_last_in_last_case: -1,
            allows_yield_stacking: true,
            statements: Vec::new(),
        }
    }
}

fn fix_with(options: &Options, s: &mut Stream) -> bool {
    const JUMPS: &[&[u8]] = &[b"goto", b"break", b"continue", b"return", b"throw"];
    space_lines(s, |lines, i| {
        let s = lines.s;
        // "yield from" is one token
        let is_yield = |j: &usize| {
            let word = s.at(*j).value.get(..5);
            s.kind(*j) == Kind::Keyword && word.is_some_and(|w| w.eq_ignore_ascii_case(b"yield"))
        };
        let keyword = match s.at(i).value.len() {
            _ if !is_yield(&i) => s.at(i).value.to_ascii_lowercase(),
            5 => b"yield".to_vec(),
            _ => b"yield_from".to_vec(),
        };
        let is_jump = s.is_any_keyword(Some(i), JUMPS);
        if !is_jump && !is_yield(&i) || !is_listed(&options.statements, &keyword) {
            return;
        }
        let (mut is_after_yield, mut is_before_yield) = (false, false);
        if is_yield(&i) {
            if is_part_of_expression(s, i) {
                return;
            }
            if options.allows_yield_stacking {
                let previous = (0..i).rev().find(is_yield);
                let next = (i + 1..s.len()).find(is_yield);
                is_after_yield = previous.is_some_and(|p| breaks_between(s, p, i) == 1);
                is_before_yield = next.is_some_and(|n| breaks_between(s, i, n) == 1);
            }
        }
        if lines.is_throw_expression(i) {
            return;
        }
        if !is_after_yield {
            lines.check_before_with(i, options.before, |lines| {
                match options.before_first_in_case >= 0 && lines.is_first_in_case(i) {
                    true => options.before_first_in_case,
                    false => options.before_first,
                }
            });
        }
        if !is_before_yield {
            lines.check_after_with(i, options.after, |lines, end| {
                if options.after_last_in_last_case >= 0 && lines.is_last_in_last_case(end) {
                    options.after_last_in_last_case
                } else if options.after_last_in_case >= 0 && lines.is_last_in_case(end) {
                    options.after_last_in_case
                } else {
                    options.after_last
                }
            });
        }
    })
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
