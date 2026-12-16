use std::ops::Range;

use crate::array_items::top_level;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes a semicolon after another one, after a block or at its start.
pub struct UselessSemicolon;

impl Fixer for UselessSemicolon {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\UselessSemicolonSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/UselessSemicolonSniff.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        loop {
            let useless: Vec<usize> = code_tokens(s)
                .into_iter()
                .filter(|&i| s.is_punct(Some(i), b";") && is_useless(s, i))
                .collect();
            if useless.is_empty() {
                return changed;
            }
            *s = Stream::from_source(&without(s, &useless));
            changed = true;
        }
    }
}

fn is_useless(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_meaningful(i) else {
        return false;
    };
    s.kind(prev) == Kind::OpenTag
        || s.is_punct(Some(prev), b"{")
        || s.is_punct(Some(prev), b";") && !in_for_header(s, i)
        || s.is_punct(Some(prev), b"}")
            && s.match_backward(prev)
                .is_some_and(|open| opens_statement_block(s, open))
}

/// One of the two semicolons of "for (;;)"
fn in_for_header(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    let open = (0..i).rev().find(|&j| {
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            depth += 1;
        } else if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            depth -= 1;
        }
        depth < 0
    });
    let Some(open) = open.filter(|&open| {
        s.is_punct(Some(open), b"(") && s.is_keyword(s.prev_meaningful(open), b"for")
    }) else {
        return false;
    };
    let close = s.match_forward(open).unwrap_or(i);
    !top_level(s, i, close).any(|j| s.is_punct(Some(j), b";"))
}

/// The "{" opens a block that is a statement, unlike the one of a closure, an
/// anonymous class or a match.
fn opens_statement_block(s: &Stream, open: usize) -> bool {
    // "use Foo\{A, B}", "use function Foo\{a, b}"
    if s.is_punct(s.prev_meaningful(open), b"\\") {
        return false;
    }
    if opens_trait_use(s, open) {
        return true;
    }
    let mut j = open;
    while j > 0 {
        j -= 1;
        let t = s.at(j);
        match t.kind {
            Kind::Variable => return false,
            Kind::Punct => match t.value.as_slice() {
                b")" | b"]" => match s.match_backward(j) {
                    Some(start) => j = start,
                    None => return false,
                },
                b";" | b"{" | b"}" | b"(" | b"[" | b"->" | b"?->" | b"::" | b"=" => return false,
                _ => {}
            },
            Kind::Keyword => match t.value.to_ascii_lowercase().as_slice() {
                b"match" => return false,
                b"function" => return !is_closure(s, j),
                b"class" => return !s.is_anonymous_class(j),
                b"interface" | b"trait" | b"enum" | b"switch" | b"if" | b"elseif" | b"else"
                | b"for" | b"foreach" | b"while" | b"do" | b"try" | b"catch" | b"finally"
                | b"declare" | b"namespace" => return true,
                _ => {}
            },
            _ => {}
        }
    }
    false
}

fn opens_trait_use(s: &Stream, open: usize) -> bool {
    let mut prev = s.prev_meaningful(open);
    while let Some(p) = prev {
        if s.kind(p) != Kind::Ident && !s.is_any_punct(prev, &[b"\\", b","]) {
            return s.is_keyword(prev, b"use");
        }
        prev = s.prev_meaningful(p);
    }
    false
}

fn is_closure(s: &Stream, function: usize) -> bool {
    let mut next = s.next_meaningful(function);
    if let Some(n) = next.filter(|_| s.is_punct(next, b"&")) {
        next = s.next_meaningful(n);
    }
    s.is_punct(next, b"(")
}

/// The source without the semicolons and the space around them, as far as one
/// removal does not touch the space that another one takes.
fn without(s: &Stream, semicolons: &[usize]) -> Vec<u8> {
    let source = s.render();
    let eol = match source.iter().position(|c| matches!(c, b'\r' | b'\n')) {
        Some(p) if source[p..].starts_with(b"\r\n") => &b"\r\n"[..],
        Some(p) => &source[p..=p],
        None => b"\n",
    };
    let mut starts = Vec::with_capacity(s.len());
    let mut pos = 0;
    for t in s.tokens() {
        starts.push(pos);
        pos += t.value.len();
    }
    let mut out = Vec::with_capacity(source.len());
    let mut end = 0;
    for &i in semicolons {
        let range = with_space(s, i, starts[i], eol);
        if range.start < end {
            continue;
        }
        out.extend_from_slice(&source[end..range.start]);
        end = range.end;
        let after_tag = out.len() >= 5 && out[out.len() - 5..].eq_ignore_ascii_case(b"<?php");
        let space = &source[range.start..starts[i]];
        if after_tag && !source[end..].first().is_none_or(u8::is_ascii_whitespace) {
            // PHP needs a blank after "<?php"
            out.extend_from_slice(if space.is_empty() { b" " } else { &space[..1] });
        }
    }
    out.extend_from_slice(&source[end..]);
    out
}

/// The semicolon at i with the space of its line and the line break before it.
/// Only a line without any blank in it stops the search.
fn with_space(s: &Stream, i: usize, pos: usize, eol: &[u8]) -> Range<usize> {
    let mut range = pos..pos + 1;
    if i > 0 && s.kind(i - 1) == Kind::Whitespace {
        let mut space = s.at(i - 1).value.as_slice();
        if i > 1 && s.at(i - 2).is_line_comment() {
            let ended_line = space.iter().position(|&c| c == b'\n').map_or(0, |p| p + 1);
            space = &space[ended_line..];
        }
        for line in space.split_inclusive(|&c| c == b'\n').rev() {
            range.start -= line.len();
            if line == eol {
                break;
            }
        }
    }
    if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
        for line in s.at(i + 1).value.split_inclusive(|&c| c == b'\n') {
            if line == eol {
                break;
            }
            range.end += line.len();
        }
    }
    range
}
