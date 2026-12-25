use super::no_whitespace_before_comma_in_array::is_construct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Replaces elseif with if when every branch before it exits.
pub struct NoSuperfluousElseif;

impl Fixer for NoSuperfluousElseif {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoSuperfluousElseifFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoSuperfluousElseifFixer.php")
    }

    fn priority(&self) -> i32 {
        39
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let is_elseif = s.is_keyword(Some(i), b"elseif")
                || (s.is_keyword(Some(i), b"else") && s.is_keyword(s.next_meaningful(i), b"if"));
            if is_elseif && is_superfluous_else(s, i) {
                to_if(s, i);
                changed = true;
            }
        }
        changed
    }
}

/// AbstractNoUselessElseFixer::isSuperfluousElse: each branch before the else
/// at i ends with return, throw, break, continue, exit or goto.
pub(super) fn is_superfluous_else(s: &Stream, i: usize) -> bool {
    exiting_if(s, i).is_some_and(|start| {
        // an "if" that is the body of a statement without braces keeps its else,
        // which would leave that statement otherwise (PHP-CS-Fixer#10033)
        let before = s.prev_meaningful(start);
        !s.is_punct(before, b")") && !s.is_keyword(before, b"do")
    })
}

/// The "if" of the else at i, when each branch before the else ends with
/// return and alike.
pub(super) fn exiting_if(s: &Stream, i: usize) -> Option<usize> {
    let mut branch = i;
    loop {
        let (start, end) = previous_branch(s, branch)?;
        branch = start;
        if !always_exits(s, start, end) {
            return None;
        }
        if s.is_keyword(Some(start), b"if") {
            return Some(start);
        }
    }
}

/// The keyword and the last token of the branch before the one at i.
fn previous_branch(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let end = s.prev_meaningful(i)?;
    let body = if s.is_punct(Some(end), b"}") {
        s.match_backward(end)?
    } else {
        end
    };
    let start = (0..body).rev().find(|&j| {
        s.is_any_keyword(Some(j), &[b"if", b"else", b"elseif"]) && !names_argument(s, j)
    })?;
    let before = s.prev_meaningful(start);
    let is_else_if = s.is_keyword(Some(start), b"if") && s.is_keyword(before, b"else");
    Some((before.filter(|_| is_else_if).unwrap_or(start), end))
}

fn always_exits(s: &Stream, start: usize, end: usize) -> bool {
    let last = if s.is_punct(Some(end), b"}") {
        s.prev_meaningful(end)
    } else {
        Some(end)
    };
    let Some(last) = last
        .filter(|&last| s.is_punct(Some(last), b";") && !s.is_punct(s.prev_meaningful(last), b"{"))
    else {
        return false;
    };
    let Some(exit) = (0..last).rev().find(|&j| starts_or_ends_statement(s, j)) else {
        return false;
    };
    if s.is_punct(Some(exit), b";")
        || s.kind(exit) == Kind::CloseTag
        || s.is_keyword(Some(exit), b"if")
    {
        return false;
    }
    // "$a ?? throw ..."
    if s.is_keyword(Some(exit), b"throw") && !s.is_any_punct(s.prev_meaningful(exit), &[b";", b"{"])
    {
        return false;
    }
    !is_in_conditional(s, exit, start) && !is_in_unbraced_condition(s, exit, start)
}

fn starts_or_ends_statement(s: &Stream, j: usize) -> bool {
    match s.kind(j) {
        Kind::CloseTag => true,
        Kind::Punct => s.at(j).value == b";",
        Kind::Ident => is_exit(s, j),
        Kind::Keyword => {
            is_exit(s, j)
                || (s.is_any_keyword(
                    Some(j),
                    &[b"break", b"continue", b"goto", b"if", b"return", b"throw"],
                ) && !names_argument(s, j))
        }
        _ => false,
    }
}

pub(super) fn is_exit(s: &Stream, j: usize) -> bool {
    let v = &s.at(j).value;
    (v.eq_ignore_ascii_case(b"exit") || v.eq_ignore_ascii_case(b"die")) && is_construct(s, j)
}

fn names_argument(s: &Stream, j: usize) -> bool {
    s.next_meaningful(j)
        .is_some_and(|n| s.is_named_argument_colon(n))
}

fn is_in_conditional(s: &Stream, i: usize, start: usize) -> bool {
    let before = (0..i)
        .rev()
        .find(|&j| s.is_any_punct(Some(j), &[b")", b";", b":"]));
    s.is_punct(before, b":")
        || before
            .filter(|&p| s.is_punct(Some(p), b")"))
            .and_then(|close| s.match_backward(close))
            .and_then(|open| s.prev_meaningful(open))
            .is_some_and(|control| control > start)
}

fn is_in_unbraced_condition(s: &Stream, i: usize, start: usize) -> bool {
    let mut j = i;
    while j > start {
        if s.at(j).is_trivia() {
            let Some(prev) = s.prev_meaningful(j) else {
                return false;
            };
            j = prev;
        }
        if s.is_any_keyword(Some(j), &[b"if", b"elseif", b"else"]) {
            return true;
        }
        if s.is_punct(Some(j), b";") {
            return false;
        }
        let is_block = s.is_punct(Some(j), b"{");
        if is_block {
            let Some(prev) = s.prev_meaningful(j) else {
                return false;
            };
            j = prev;
            if !s.is_punct(Some(j), b")") && !s.is_keyword(Some(j), b"do") {
                return false;
            }
        }
        if s.is_punct(Some(j), b")") {
            let Some(control) = s.match_backward(j).and_then(|open| s.prev_meaningful(open)) else {
                return false;
            };
            j = control;
            if is_block && s.is_any_keyword(Some(j), &[b"if", b"elseif"]) {
                return false;
            }
        } else if j == 0 {
            return false;
        } else {
            j -= 1;
        }
    }
    false
}

/// Makes the elseif or "else if" at i an if, on a line of its own.
fn to_if(s: &mut Stream, i: usize) {
    if s.is_keyword(Some(i), b"else") {
        s.remove_and_merge_space(i);
    } else {
        s.set_value(i, b"if");
    }
    let line_break = (1..i).rev().find_map(|j| {
        let t = s.at(j);
        let mut v = t.value.as_slice();
        // PHP takes the line break behind "<?php" for a part of the tag
        if s.kind(j - 1) == Kind::OpenTag {
            v = v
                .strip_prefix(b"\r\n")
                .or_else(|| v.strip_prefix(b"\n"))
                .unwrap_or(v);
        }
        let end = v.iter().rposition(|c| matches!(c, b'\n' | b'\r'))?;
        let start = end - usize::from(end > 0 && v[..=end].ends_with(b"\r\n"));
        (t.kind == Kind::Whitespace).then(|| v[start..].to_vec())
    });
    let Some(line_break) = line_break else {
        return;
    };
    if s.kind(i - 1) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, line_break));
    } else if !s.at(i - 1).has_newline() {
        s.set_value(i - 1, line_break);
    }
}
