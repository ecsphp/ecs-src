use super::slevomat_trait_use_order::trait_uses;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::line_breaks;
use crate::phpcs::line_end;
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::{Kind, Token};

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

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut gaps: Vec<Gap> = Vec::new();
            for uses in trait_uses(s) {
                gaps.extend(
                    s.prev_meaningful(uses[0].0)
                        .map(|before| (before, 2, false)),
                );
                gaps.push((uses[uses.len() - 1].1, 2, true));
                for pair in uses.windows(2) {
                    let end = pair[0].1;
                    if s.prev_meaningful(pair[1].0) == Some(end) {
                        gaps.push((end, 1, false));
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
