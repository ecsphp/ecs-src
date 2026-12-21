use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{function_body, inside_brackets, line_breaks, through_first_break};
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Leaves one blank line before the "}" of a function, but none in a nested one.
pub struct FunctionClosingBraceSpaceSniff;

impl Fixer for FunctionClosingBraceSpaceSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionClosingBraceSpaceSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/FunctionClosingBraceSpaceSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let bodies: Vec<usize> = (0..s.len())
            .filter_map(|i| function_body(s, i))
            .map(|(open, _)| open)
            .collect();
        let is_nested = inside_brackets(s, |i, around| {
            around || s.is_punct(Some(i), b"(") || bodies.contains(&i)
        });
        let eol = line_end(s);
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if let Some((_, close)) = function_body(s, i) {
                changed |= fix_brace(s, close, is_nested[i], eol);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_brace(s: &mut Stream, close: usize, is_nested: bool, eol: &[u8]) -> bool {
    let Some(last) = s.prev_non_whitespace(close) else {
        return false;
    };
    let has_space = last + 1 < close;
    let space = match has_space {
        true => s.at(close - 1).value.to_vec(),
        false => Vec::new(),
    };
    let comment_end = if has_space {
        s.comment_newline(close - 1)
    } else {
        0
    };
    let (kept, own) = space.split_at(comment_end);
    let last_line_start = own.len() - after_last_line_start(own).len();
    let fixed = match (
        line_breaks(&s.at(last).value) + line_breaks(&space),
        is_nested,
    ) {
        (0, _) if own.is_empty() || is_nested => [&space, eol].concat(),
        (0 | 1, false) if own.is_empty() => [&space, eol].concat(),
        (0 | 1, false) => [kept, &own[..last_line_start], eol, &own[last_line_start..]].concat(),
        (0..=1, true) | (2, false) => return false,
        (_, true) if has_space => [kept, without_blank_lines(own, comment_end > 0)].concat(),
        (_, false) if has_space => [kept, eol].concat(),
        _ => return false,
    };
    if fixed == space {
        return false;
    }
    if has_space {
        s.set_value(close - 1, fixed);
    } else {
        s.insert_at(close, Token::new(Kind::Whitespace, fixed));
    }
    // a second line break follows the first
    let close = if has_space { close } else { close + 1 };
    fix_brace(s, close, is_nested, eol);
    true
}

/// The last line of v, which can be one that ends with a line break.
fn after_last_line_start(v: &[u8]) -> &[u8] {
    let mut rest = v;
    loop {
        let line = through_first_break(rest).len();
        if line == rest.len() {
            return rest;
        }
        rest = &rest[line..];
    }
}

fn without_blank_lines(v: &[u8], follows_break: bool) -> &[u8] {
    let mut rest = v;
    while line_breaks(rest) > usize::from(!follows_break) {
        rest = &rest[through_first_break(rest).len()..];
    }
    rest
}
