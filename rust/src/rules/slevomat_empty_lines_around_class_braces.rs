use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::{class_body_open, line_breaks, through_first_break};
use crate::phpcs::line_end;
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Leaves one blank line after the "{" of a class and one before its "}".
pub struct EmptyLinesAroundClassBraces;

impl Fixer for EmptyLinesAroundClassBraces {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/EmptyLinesAroundClassBracesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let eol = line_end(s);
            // the place of the whitespace and whether it is the one after a "{"
            let mut gaps: Vec<(usize, bool)> = Vec::new();
            for open in (0..s.len()).filter_map(|i| class_body_open(s, i)) {
                if let Some(close) = s.match_forward(open) {
                    gaps.push((open + 1, true));
                    if s.next_non_whitespace(open) != Some(close) {
                        let has_space = s.kind(close - 1) == Kind::Whitespace;
                        gaps.push((close - usize::from(has_space), false));
                    }
                }
            }
            gaps.sort_unstable();
            let mut changed = false;
            for &(i, is_start) in gaps.iter().rev() {
                changed |= fix_gap(s, i, is_start, eol);
            }
            changed
        })
    }
}

fn fix_gap(s: &mut Stream, i: usize, is_start: bool, eol: &[u8]) -> bool {
    let has_space = s.kind(i) == Kind::Whitespace;
    let space = match has_space {
        true => s.at(i).value.to_vec(),
        false => Vec::new(),
    };
    let breaks = line_breaks(&space);
    let is_empty = is_start && s.is_punct(Some(i + usize::from(has_space)), b"}");
    let missing = eol.repeat(2usize.saturating_sub(breaks));
    let fixed = match (breaks, is_start) {
        (2, _) => return false,
        (0, _) if is_empty => eol.repeat(2),
        (1, _) if is_empty => [eol, through_first_break(&space)].concat(),
        _ if is_empty => {
            let kept = without_extra_lines(&space, eol);
            match line_breaks(&kept) {
                2 => kept,
                _ => lines(&kept).take(2).collect::<Vec<_>>().concat(),
            }
        }
        (0 | 1, true) => [missing, space.clone()].concat(),
        (0 | 1, false) => [space.clone(), missing].concat(),
        (_, true) => without_extra_lines(&space, eol),
        (_, false) => {
            let comment_end = s.comment_newline(i);
            let lines = space[comment_end..].split_inclusive(|&c| c == b'\n');
            [
                &space[..comment_end],
                &lines.take(2).collect::<Vec<_>>().concat(),
            ]
            .concat()
        }
    };
    if fixed == space {
        return false;
    }
    let space = Token::new(Kind::Whitespace, fixed);
    if has_space {
        s.set(i, space);
    } else {
        s.insert_at(i, space);
    }
    true
}

fn lines(v: &[u8]) -> impl Iterator<Item = &[u8]> {
    v.split_inclusive(|&c| c == b'\n')
}

/// Drops the empty lines after the first two line breaks.
fn without_extra_lines(space: &[u8], eol: &[u8]) -> Vec<u8> {
    let lines: Vec<&[u8]> = lines(space).collect();
    let extra = lines[2..].iter().take_while(|line| **line == eol).count();
    [lines[..2].concat(), lines[2 + extra..].concat()].concat()
}
