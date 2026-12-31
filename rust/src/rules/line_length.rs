use super::standalone_line_constructor_param::break_parameters;
use crate::array_items::opens_array;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::{config_bool, config_int};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Breaks arrays, parameters and arguments of lines over 120 characters, one
/// item per line, and joins the ones that fit in a line.
#[derive(Clone)]
pub struct LineLength {
    pub line_length: i64,
    pub break_long_lines: bool,
    pub inline_short_lines: bool,
}

impl Default for LineLength {
    fn default() -> Self {
        LineLength {
            line_length: 120,
            break_long_lines: true,
            inline_short_lines: true,
        }
    }
}

impl Fixer for LineLength {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}LineLength/LineLengthFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let default = LineLength::default();
        Some(Box::new(LineLength {
            line_length: config_int(options, "line_length", default.line_length),
            break_long_lines: config_bool(options, "break_long_lines").unwrap_or(true),
            inline_short_lines: config_bool(options, "inline_short_lines").unwrap_or(true),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // where the last break was added
        let mut broken = None;
        // found again after a break, as that moves them
        let mut array_ends = None;
        for i in (0..s.len()).rev() {
            let len = s.len();
            let block = if s.is_punct(Some(i), b"]") {
                s.match_backward(i)
                    .filter(|&open| opens_array(s, open) && can_change(s, open, i))
                    .filter(|_| array_ends.get_or_insert_with(|| literal_ends(s))[i])
                    .map(|open| (open, i))
            } else {
                find_block(s, i, broken)
            };
            if let Some((open, close)) = block {
                changed |= transform(self, s, open, close);
            }
            if s.len() > len {
                broken = Some(i);
                array_ends = None;
            }
        }
        changed
    }
}

/// The parentheses of the call that ends at i or of what starts there.
fn find_block(s: &Stream, i: usize, broken: Option<usize>) -> Option<(usize, usize)> {
    let t = s.at(i);
    match t.kind {
        Kind::Punct if t.value == b")" => called_block(s, i),
        Kind::AttributeStart => {
            let end = s.attribute_end(i)?;
            let open = s.next_punct(i, &[b"("]).filter(|&open| open < end)?;
            let close = s.match_forward(open)?;
            // Symplify no longer finds the block when it broke one in it
            let is_broken = broken.is_some_and(|at| (open..=close).contains(&at));
            (!is_broken && can_change(s, open, close)).then_some((open, close))
        }
        Kind::Keyword => {
            let is_function = s.is_keyword(Some(i), b"function");
            let next = s.next_meaningful(i);
            let is_closure_use = s.is_keyword(Some(i), b"use") && s.is_punct(next, b"(");
            if !is_function && !is_closure_use && !s.is_keyword(Some(i), b"new") {
                return None;
            }
            let open = s
                .next_punct(i, &[b"(", b";"])
                .filter(|&open| s.is_punct(Some(open), b"("))?;
            let close = s.match_forward(open)?;
            // standalone_line_constructor_param has those
            let is_constructor = is_function
                && s.prev_meaningful(open).is_some_and(|name| {
                    name > i && s.at(name).value.eq_ignore_ascii_case(b"__construct")
                });
            let is_empty = s.next_meaningful(open) == Some(close);
            (!is_constructor && !is_empty && can_change(s, open, close)).then_some((open, close))
        }
        _ => None,
    }
}

/// The parentheses of a call or declaration with a name that starts in lowercase.
fn called_block(s: &Stream, close: usize) -> Option<(usize, usize)> {
    let open = s.match_backward(close).filter(|&open| open > 0)?;
    let name = s.at(open - 1);
    let is_called = name.kind == Kind::Ident
        && name.value.first().is_some_and(u8::is_ascii_lowercase)
        && !matches!(name.value.as_slice(), b"eval" | b"exit" | b"die");
    let has_comment = || {
        s.tokens()[open..close]
            .iter()
            .any(|t| t.kind == Kind::Comment)
    };
    (is_called && open + 1 != close && !has_comment()).then_some((open, close))
}

/// No comments or keys are between the brackets, and no heredoc comes first.
fn can_change(s: &Stream, open: usize, close: usize) -> bool {
    let starts_with_heredoc = s
        .next_meaningful(open)
        .map(|first| s.at(first))
        .is_some_and(|t| {
            t.starts_heredoc()
                || (t.is_literal()
                    && !t.is_shell_exec()
                    && t.value.windows(3).any(|part| part == b"<<<"))
        });
    close - open > 1
        && !starts_with_heredoc
        && !s.tokens()[open + 1..close]
            .iter()
            .any(|t| t.kind == Kind::Comment || t.is(Kind::Punct, b"=>"))
}

const VISIBILITY: &[&[u8]] = &[b"public", b"protected", b"private"];

fn transform(rule: &LineLength, s: &mut Stream, open: usize, close: usize) -> bool {
    // also of an anonymous class between them
    let is_promoted =
        |i: usize| s.is_any_keyword(Some(i), VISIBILITY) && s.enclosing_parameter_list(i).is_some();
    if (open..close).any(is_promoted) {
        return false;
    }
    if first_line_is_long(s, open, rule.line_length) {
        return rule.break_long_lines && break_parameters(s, open, close);
    }
    !joined_line_is_long(s, open, close, rule.line_length)
        && rule.inline_short_lines
        && join_lines(s, open, close)
}

/// FirstLineLengthResolver: the line of the "(", up to the next line break.
fn first_line_is_long(s: &Stream, open: usize, max: i64) -> bool {
    let is_break = |c: &&u8| **c == b'\n';
    let mut length = 0;
    for i in (0..=open).rev() {
        let v = &s.at(i).value;
        if starts_line(s.at(i)) {
            length += v.len() - v.iter().filter(is_break).count();
            break;
        }
        if let Some(br) = v.iter().rposition(|&c| c == b'\n') {
            length += v.len() - br - 1;
            // the token before the line break counts as well
            if let Some(before) = i.checked_sub(1) {
                let v = &s.at(before).value;
                length += v.len() - v.iter().filter(is_break).count();
            }
            break;
        }
        length += v.len();
    }
    for t in &s.tokens()[open + 1..] {
        let is_use = t.kind == Kind::Keyword && t.value.eq_ignore_ascii_case(b"use");
        if length as i64 > max || t.value.starts_with(b"\n") || is_use {
            break;
        }
        if let Some(br) = t.value.iter().position(|&c| c == b'\n') {
            length += br;
            break;
        }
        length += t.value.len();
    }
    length as i64 > max
}

fn starts_line(t: &Token) -> bool {
    t.value == b"<?php" || t.value.starts_with(b"\n")
}

/// LineLengthResolver: the line when the items between the brackets share it.
fn joined_line_is_long(s: &Stream, open: usize, close: usize, max: i64) -> bool {
    let mut length = 0;
    for i in (0..=open).rev() {
        if starts_line(s.at(i)) {
            length += line_start_length(s, i);
            break;
        }
        length += s.at(i).value.len();
    }
    for t in &s.tokens()[open..close] {
        length += match t.kind {
            Kind::Whitespace => 1,
            _ => t.value.len(),
        };
    }
    for t in &s.tokens()[close..] {
        if length as i64 > max || t.value.starts_with(b"\n") {
            break;
        }
        length += t.value.len();
    }
    length as i64 > max
}

/// For PHP, the first line break after "<?php" is part of the tag.
fn line_start_length(s: &Stream, i: usize) -> usize {
    let v = s.at(i).value.as_slice();
    if i == 0 || s.kind(i) != Kind::Whitespace || !s.at(i - 1).value.starts_with(b"<?php") {
        return v.len();
    }
    let rest = v.strip_prefix(b"\r").unwrap_or(v);
    let rest = rest.strip_prefix(b"\n").unwrap_or(rest);
    match rest.iter().any(|c| matches!(c, b'\n' | b'\r')) {
        true => rest.len(),
        false => s.at(i - 1).value.len() + v.len(),
    }
}

/// TokensInliner: arrays and bodies in the block stay as they are.
fn join_lines(s: &mut Stream, open: usize, close: usize) -> bool {
    let mut changed = false;
    let mut i = open;
    while i + 1 < close {
        i += 1;
        let array = s
            .next_meaningful(i)
            .filter(|&next| s.is_keyword(Some(i), b"array") && s.is_punct(Some(next), b"("));
        if let Some(start) = array {
            i = s.match_forward(start).unwrap_or(i);
            continue;
        }
        if s.is_punct(Some(i), b"{") || opens_array(s, i) {
            i = s.match_forward(i).unwrap_or(i);
            continue;
        }
        // PHP lexes "( float )" as one token
        if s.is_cast_paren(i) {
            i = s.match_forward(i).unwrap_or(i);
            continue;
        }
        if s.kind(i) != Kind::Whitespace || s.at(i - 1).ends_heredoc() {
            continue;
        }
        let is_edge = s.is_any_punct(Some(i - 1), &[b"(", b"["])
            || s.is_any_punct(Some(i + 1), &[b")", b"]"])
            || s.kind(i + 1) == Kind::AttributeEnd;
        let want: &[u8] = if is_edge { b"" } else { b" " };
        if s.at(i).value != want {
            s.set_value(i, want);
            changed = true;
        }
    }
    changed
}

struct Bracket {
    seen_as: bool,
    is_foreach: bool,
    is_destructuring: bool,
}

/// Whether the token at each index ends an array that is no destructuring target.
pub(super) fn literal_ends(s: &Stream) -> Vec<bool> {
    let mut ends = vec![false; s.len()];
    let mut brackets: Vec<Bracket> = Vec::new();
    for i in 0..s.len() {
        if s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
            brackets.pop();
        } else if s.is_any_punct(Some(i), &[b"(", b"{"]) {
            let prev = s.prev_meaningful(i);
            let is_paren = s.is_punct(Some(i), b"(");
            brackets.push(Bracket {
                seen_as: false,
                is_foreach: is_paren && s.is_keyword(prev, b"foreach"),
                is_destructuring: is_paren && s.is_keyword(prev, b"list"),
            });
        } else if s.is_punct(Some(i), b"[") {
            let close = s.match_forward(i);
            let prev = s.prev_meaningful(i);
            let parent = brackets.last();
            let is_destructuring = s
                .is_punct(close.and_then(|close| s.next_meaningful(close)), b"=")
                || s.is_keyword(prev, b"as")
                || parent.is_some_and(|parent| {
                    parent.is_destructuring
                        || (parent.is_foreach && parent.seen_as && s.is_punct(prev, b"=>"))
                });
            if let Some(close) = close {
                ends[close] = !is_destructuring && opens_array(s, i);
            }
            brackets.push(Bracket {
                seen_as: false,
                is_foreach: false,
                is_destructuring: is_destructuring && !s.is_offset_open(i),
            });
        } else if s.is_keyword(Some(i), b"as")
            && let Some(bracket) = brackets.last_mut()
        {
            bracket.seen_as = true;
        }
    }
    ends
}
