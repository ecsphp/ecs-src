use super::slevomat_require_single_line_condition::Checked;
use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{expand_tabs, line_end};
use crate::sniff_properties;
use crate::statements::{breaks_between, condition, line_start, spaces_to_tabs, with_joined_space};
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let defaults = Options::default();
        let options = Options {
            checked: Checked::from_config(options),
            min_line_length: sniff_properties::int(
                options,
                "minLineLength",
                defaults.min_line_length,
            ),
            operator_on_previous_line: sniff_properties::bool(
                options,
                "booleanOperatorOnPreviousLine",
                false,
            ),
            always_split_all_parts: sniff_properties::bool(
                options,
                "alwaysSplitAllConditionParts",
                false,
            ),
        };
        with_options(RequireMultiLineCondition, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

struct Options {
    checked: Checked,
    min_line_length: i64,
    /// The line breaks go behind the boolean operators, not before them.
    operator_on_previous_line: bool,
    /// A condition over fewer lines than it has parts is split too.
    always_split_all_parts: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            checked: Checked::default(),
            min_line_length: 121,
            operator_on_previous_line: false,
            always_split_all_parts: false,
        }
    }
}

fn fix_with(options: &Options, s: &mut Stream) -> bool {
    with_joined_space(s, |s| {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) == Kind::Keyword
                && options.checked.takes(&s.at(i).value.to_ascii_lowercase())
                && let Some((open, close)) = condition(s, i)
                && !is_skipped(s, i, close, options)
                && let Some(mut breaks) = breaks(s, open, close, options)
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

fn is_skipped(s: &Stream, keyword: usize, close: usize, options: &Options) -> bool {
    s.is_keyword(Some(keyword), b"while")
        && options
            .checked
            .skips_while(s.is_punct(s.next_meaningful(close), b"{"))
}

fn is_boolean(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"&&", b"||"]) || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
}

/// The tokens that get a new line after them, with that line's indentation.
fn breaks(
    s: &Stream,
    open: usize,
    close: usize,
    options: &Options,
) -> Option<Vec<(usize, Vec<u8>)>> {
    let booleans = (open..close).filter(|&i| is_boolean(s, i)).count();
    if booleans == 0 {
        return None;
    }
    let start = s.next_meaningful(open)?;
    let end = s.prev_meaningful(close)?;
    let starts_on_new_line = breaks_between(s, open, start) > 0;
    let ends_on_new_line = breaks_between(s, end, close) > 0;
    let lines = breaks_between(s, start, end) + 1;
    let is_reported = match lines {
        1 => {
            options.min_line_length == 0
                || line_length(s, open, close, start, end) as i64 >= options.min_line_length
        }
        _ => options.always_split_all_parts && lines < booleans + 1,
    };
    if !is_reported {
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
            let left = match options.operator_on_previous_line {
                true => i,
                false => before(i)?,
            };
            out.push((left, line(level)));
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
    let length = expand_tabs(&before, 0).0.len() + text(open + 1, close).trim_ascii().len();
    length + expand_tabs(after.trim_ascii_end(), length).0.len()
}
