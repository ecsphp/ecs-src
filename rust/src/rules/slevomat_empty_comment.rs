use crate::calls::space;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::line_breaks;
use crate::phpcs::{expand_tabs, line_end, spaces_to_tabs};
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes comments without any text.
pub struct EmptyComment;

impl Fixer for EmptyComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\EmptyCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/EmptyCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, remove_empty)
    }
}

fn remove_empty(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        if i > 0 && is_empty(s, i) && !is_gap(s, i) {
            i = remove(s, i);
            changed = true;
        } else {
            i += 1;
        }
    }
    changed
}

fn is_empty(s: &Stream, i: usize) -> bool {
    let v = s.at(i).value.as_slice();
    if !s.at(i).is_comment() {
        return false;
    }
    let is_space = |c: &u8| matches!(c, b'\t'..=b'\r' | b' ');
    if s.at(i).is_line_comment() {
        return v
            .strip_prefix(b"//")
            .unwrap_or(&v[1..])
            .iter()
            .all(is_space);
    }
    v.len() >= 4
        && v.ends_with(b"*/")
        && v[1..v.len() - 1].iter().all(|c| *c == b'*' || is_space(c))
}

/// The line comment at i separates two parts of a text over several comments.
fn is_gap(s: &Stream, i: usize) -> bool {
    if !s.at(i).is_line_comment() {
        return false;
    }
    let is_next_line = |a: usize, b: usize| {
        let between = &s.tokens()[a.min(b) + 1..a.max(b)];
        s.at(b).is_line_comment()
            && between.iter().map(|t| line_breaks(&t.value)).sum::<usize>() == 1
    };
    let has_text = |step: &dyn Fn(usize) -> Option<usize>| {
        let mut at = i;
        while let Some(next) = step(at).filter(|&next| is_next_line(at, next)) {
            if !is_empty(s, next) {
                return true;
            }
            at = next;
        }
        false
    };
    has_text(&|at| s.prev_non_whitespace(at)) && has_text(&|at| s.next_non_whitespace(at))
}

/// Returns the index of what comes next.
fn remove(s: &mut Stream, i: usize) -> usize {
    let has_space = s.kind(i - 1) == Kind::Whitespace;
    let before = i - usize::from(has_space);
    let space_before = if has_space {
        s.at(i - 1).value.to_vec()
    } else {
        Vec::new()
    };
    let has_space_after = i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace;
    let after = i + usize::from(has_space_after);
    let mut space_after = if has_space_after {
        s.at(i + 1).value.to_vec()
    } else {
        Vec::new()
    };
    let is_line = s.at(i).is_line_comment();
    if space_before.contains(&b'\n') {
        space_after = without_line(&space_after, is_line, line_end(s));
    }
    let mut kept = [with_tabs(&trim_end(&space_before)), space_after].concat();
    if kept.is_empty() && after + 1 < s.len() && needs_space(s.at(before - 1), s.at(after + 1)) {
        kept = space().value.into();
    }
    let tokens = if kept.is_empty() {
        Vec::new()
    } else {
        vec![Token::new(Kind::Whitespace, kept)]
    };
    s.replace_range(before, after, tokens);
    before
}

/// Drops the rest of the line of the comment, or a blank line after it.
fn without_line(space: &[u8], is_line: bool, eol: &[u8]) -> Vec<u8> {
    let own_break = match space {
        [b'\r', b'\n', ..] => 2,
        [b'\r' | b'\n', ..] => 1,
        _ => 0,
    };
    let rest = &space[if is_line { own_break } else { 0 }..];
    let end = rest
        .iter()
        .position(|&c| c == b'\n')
        .map_or(rest.len(), |at| at + 1);
    let (line, others) = rest.split_at(end);
    let blanks = line
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    if line[blanks..].starts_with(eol) {
        return others.to_vec();
    }
    [with_tabs(line), others.to_vec()].concat()
}

fn with_tabs(space: &[u8]) -> Vec<u8> {
    let lines = space.split_inclusive(|&c| c == b'\n');
    lines
        .flat_map(|line| spaces_to_tabs(&expand_tabs(line, 0).0))
        .collect()
}

/// Without the blanks at the end, also when a last line break follows them.
fn trim_end(space: &[u8]) -> Vec<u8> {
    let (body, newline) = match space.strip_suffix(b"\n") {
        Some(body) => (body, &b"\n"[..]),
        None => (space, &b""[..]),
    };
    let end = body
        .iter()
        .rposition(|c| !matches!(c, b' ' | b'\t'))
        .map_or(0, |at| at + 1);
    [&body[..end], newline].concat()
}

/// The tokens would become others without a space between them.
fn needs_space(a: &Token, b: &Token) -> bool {
    if a.kind == Kind::OpenTag {
        return true;
    }
    let joined = Stream::from_source(&[b"<?php ", a.value.as_slice(), &b.value].concat());
    let values = joined.tokens().iter().filter(|t| !t.is_trivia()).skip(1);
    !values.map(|t| &t.value).eq([&a.value, &b.value])
}
