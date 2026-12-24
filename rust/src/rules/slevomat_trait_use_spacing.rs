use super::slevomat_trait_use_order::trait_uses;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::line_breaks;
use crate::json::Value;
use crate::phpcs::line_end;
use crate::sniff_properties::{int, nullable_int};
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Leaves a blank line before the first trait use and after the last one, but none between.
pub struct TraitUseSpacing;

impl Fixer for TraitUseSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/TraitUseSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let d = LinesCount::default();
        let lines = LinesCount {
            before_first: int(options, "linesCountBeforeFirstUse", d.before_first),
            before_first_in_class: nullable_int(
                options,
                "linesCountBeforeFirstUseWhenFirstInClass",
                d.before_first_in_class,
            ),
            between: int(options, "linesCountBetweenUses", d.between),
            after_last: nullable_int(options, "linesCountAfterLastUse", d.after_last),
            after_last_in_class: int(
                options,
                "linesCountAfterLastUseWhenLastInClass",
                d.after_last_in_class,
            ),
        };
        with_options(TraitUseSpacing, lines, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&LinesCount::default(), s)
    }
}

/// The blank lines around the trait uses; None leaves the lines as they are
/// or, before the first use, takes the count of a use that is not the first.
struct LinesCount {
    before_first: i64,
    before_first_in_class: Option<i64>,
    between: i64,
    after_last: Option<i64>,
    after_last_in_class: i64,
}

impl Default for LinesCount {
    fn default() -> Self {
        LinesCount {
            before_first: 1,
            before_first_in_class: None,
            between: 0,
            after_last: Some(1),
            after_last_in_class: 1,
        }
    }
}

/// The line breaks that leave so many blank lines.
fn breaks(blank_lines: i64) -> usize {
    (blank_lines + 1).max(0) as usize
}

fn fix_with(lines: &LinesCount, s: &mut Stream) -> bool {
    with_joined_space(s, |s| {
        let mut gaps: Vec<Gap> = Vec::new();
        for uses in trait_uses(s) {
            if let Some(before) = s.prev_meaningful(uses[0].0) {
                let in_class = lines.before_first_in_class;
                let count = in_class
                    .filter(|_| s.is_punct(Some(before), b"{"))
                    .unwrap_or(lines.before_first);
                gaps.push((before, breaks(count), false));
            }
            let end = uses[uses.len() - 1].1;
            let count = if s.is_punct(s.next_meaningful(end), b"}") {
                Some(lines.after_last_in_class)
            } else {
                lines.after_last
            };
            if let Some(count) = count {
                gaps.push((end, breaks(count), true));
            }
            for pair in uses.windows(2) {
                let end = pair[0].1;
                if s.prev_meaningful(pair[1].0) == Some(end) {
                    gaps.push((end, breaks(lines.between), false));
                }
            }
        }
        gaps.sort_unstable();
        let mut changed = false;
        for &gap in gaps.iter().rev() {
            changed |= set_line_breaks(s, gap);
        }
        changed
    })
}

/// A token, the number of line breaks to put after it, and whether it is the end
/// of the last use.
type Gap = (usize, usize, bool);

/// Replaces all up to the last line without spaces, and keeps the rest.
fn set_line_breaks(s: &mut Stream, (end, breaks, is_last): Gap) -> bool {
    let eol = line_end(s);
    let at = end + 1;
    let has_space = at < s.len() && s.kind(at) == Kind::Whitespace;
    let space = if has_space { &s.at(at).value[..] } else { b"" };
    let mut replaced = 0;
    let mut line_end = 0;
    for line in space.split_inclusive(|&c| c == b'\n') {
        line_end += line.len();
        if line == eol {
            replaced = line_end;
        }
    }
    // Slevomat counts the lines with spaces, but not after the last use
    let counted = if is_last { &space[..replaced] } else { space };
    if line_breaks(counted) == breaks {
        return false;
    }
    let fixed = [&eol.repeat(breaks), &space[replaced..]].concat();
    let fixed = Token::new(Kind::Whitespace, fixed);
    if has_space {
        s.set(at, fixed);
    } else {
        s.insert_at(at, fixed);
    }
    true
}
