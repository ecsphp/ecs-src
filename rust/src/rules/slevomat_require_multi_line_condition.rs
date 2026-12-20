use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{expand_tabs, line_end};
use crate::statements::{breaks_between, condition, line_start, spaces_to_tabs, with_joined_space};
use crate::stream::Stream;

const MIN_LINE_LENGTH: usize = 121;
const INDENT: &[u8] = b"    ";

/// Gives each part of a condition its own line, when the line is too long.
pub struct RequireMultiLineCondition;

impl Fixer for RequireMultiLineCondition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireMultiLineConditionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            for i in (0..s.len()).rev() {
                if s.is_any_keyword(Some(i), &[b"if", b"elseif", b"while"])
                    && let Some((open, close)) = condition(s, i)
                    && let Some(mut breaks) = breaks(s, open, close)
                {
                    breaks.sort_by_key(|&(left, _)| std::cmp::Reverse(left));
                    for (left, space) in breaks {
                        set_space_after(s, left, &spaces_to_tabs(&space));
                    }
                    changed = true;
                }
            }
            if changed {
                relex(s);
            }
            changed
        })
    }
}

fn is_boolean(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"&&", b"||"]) || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
}

/// The tokens that get a new line after them, with that line's indentation.
fn breaks(s: &Stream, open: usize, close: usize) -> Option<Vec<(usize, Vec<u8>)>> {
    if !(open..close).any(|i| is_boolean(s, i)) {
        return None;
    }
    let start = s.next_meaningful(open)?;
    let end = s.prev_meaningful(close)?;
    let starts_on_new_line = breaks_between(s, open, start) > 0;
    let ends_on_new_line = breaks_between(s, end, close) > 0;
    if breaks_between(s, start, end) > 0
        || line_length(s, open, close, start, end) < MIN_LINE_LENGTH
    {
        return None;
    }
    let indent_of = |i: usize| {
        let line = expand_tabs(&line_start(s, i), 0).0;
        let spaces = line.iter().take_while(|c| c.is_ascii_whitespace()).count();
        line[..spaces].to_vec()
    };
    let eol = line_end(s);
    let outer = indent_of(if starts_on_new_line { start } else { open });
    let mut inner = outer.clone();
    if !starts_on_new_line {
        inner.extend_from_slice(INDENT);
    }
    let line = |level: usize| [eol, &inner, &INDENT.repeat(level)].concat();
    let before = |i: usize| s.prev_non_whitespace(i);
    let mut out = Vec::new();
    if !starts_on_new_line {
        out.push((before(start)?, line(0)));
    }
    let mut level: usize = 0;
    for i in start..=end {
        if s.is_punct(Some(i), b"(") {
            level += 1;
            let nested = s.match_forward(i)?;
            if (i..nested).any(|j| is_boolean(s, j)) {
                out.push((i, line(level)));
                out.push((before(nested)?, line(level - 1)));
            }
        } else if s.is_punct(Some(i), b")") {
            level = level.saturating_sub(1);
        } else if is_boolean(s, i) {
            out.push((before(i)?, line(level)));
        }
    }
    if !ends_on_new_line {
        out.push((end, [eol, &outer].concat()));
    }
    Some(out)
}

/// How long the line is with the whole condition on it.
fn line_length(s: &Stream, open: usize, close: usize, start: usize, end: usize) -> usize {
    let text = |from: usize, to: usize| {
        let parts: Vec<&[u8]> = s.tokens()[from..to]
            .iter()
            .map(|t| t.value.as_slice())
            .collect();
        parts.concat()
    };
    let before = match breaks_between(s, open, start) {
        0 => [&line_start(s, open), &b"("[..]].concat(),
        _ => line_start(s, start),
    };
    let after_from = match breaks_between(s, end, close) {
        0 => close,
        _ => end + 1,
    };
    let mut after = Vec::new();
    for t in &s.tokens()[after_from..] {
        let until = t.value.iter().position(|&c| c == b'\n');
        after.extend_from_slice(&t.value[..until.unwrap_or(t.value.len())]);
        if until.is_some() {
            break;
        }
    }
    expand_tabs(&before, 0).0.len()
        + text(open + 1, close).trim_ascii().len()
        + after.trim_ascii_end().len()
}
