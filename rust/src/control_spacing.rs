//! Blank lines around control structures and jumps, like Slevomat's
//! AbstractControlStructureSpacing with its default counts.

use std::collections::HashMap;

use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::phpcs::line_end;
use crate::statements::{
    body_end, braces, breaks_between, condition, line_breaks, semicolon, with_joined_space,
};
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::Kind;

/// Blank lines before and after, and at the start and the end of a block.
const AROUND: usize = 1;
const AT_EDGE: usize = 0;

pub struct Lines<'a> {
    pub s: &'a Stream,
    eol: &'static [u8],
    /// The ":" of the ternary operators.
    elses: Vec<usize>,
    /// The token before each changed whitespace, and the new one.
    edits: Vec<(usize, Vec<u8>)>,
    removals: &'a mut Removals,
    pass: usize,
    /// Two checks undo each other, so the pass makes no more changes.
    is_stuck: bool,
    /// The line breaks before the token at.
    at: usize,
    breaks: usize,
}

/// How often the passes removed each line break, and in which one last, by its
/// number among the tokens and line breaks of the file.
type Removals = HashMap<usize, (usize, usize)>;

/// Runs check for each token until it leaves the spacing as it is.
pub fn space_lines(s: &mut Stream, check: impl Fn(&mut Lines, usize)) -> bool {
    with_joined_space(s, |s| {
        let mut changed = false;
        let mut removals = Removals::new();
        for pass in 1..=100 {
            let mut lines = Lines {
                s,
                eol: line_end(s),
                elses: ternaries(s).into_iter().map(|(_, colon)| colon).collect(),
                edits: Vec::new(),
                removals: &mut removals,
                pass,
                is_stuck: false,
                at: 0,
                breaks: 0,
            };
            lines.elses.sort_unstable();
            for i in 0..s.len() {
                if s.kind(i) == Kind::Keyword {
                    check(&mut lines, i);
                }
            }
            let mut edits = lines.edits;
            if edits.is_empty() {
                break;
            }
            edits.sort_by_key(|&(left, _)| std::cmp::Reverse(left));
            for (left, space) in edits {
                set_space_after(s, left, &space);
            }
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    })
}

impl Lines<'_> {
    fn is_colon(&self, i: usize) -> bool {
        self.s.is_punct(Some(i), b":") && self.elses.binary_search(&i).is_err()
    }

    /// Like is_colon, but not for the one of a goto label.
    fn opens_block(&self, i: usize) -> bool {
        let s = self.s;
        if !self.is_colon(i) {
            return false;
        }
        let label = s
            .prev_meaningful(i)
            .filter(|&p| s.kind(p) == Kind::Ident && s.at(p).value != b"\\");
        let Some(label) = label else {
            return true;
        };
        s.prev_meaningful(label).is_some_and(|p| {
            !s.is_any_punct(Some(p), &[b";", b"{", b"}"]) && s.kind(p) != Kind::OpenTag
        })
    }

    /// The "case" or "default" of a switch.
    pub fn is_case(&self, i: usize) -> bool {
        let s = self.s;
        if s.is_keyword(Some(i), b"case") {
            return !s.in_class_like_body(i);
        }
        if !s.is_keyword(Some(i), b"default") {
            return false;
        }
        let mut next = s.next_meaningful(i);
        while s.is_punct(next, b",") {
            next = next.and_then(|n| s.next_meaningful(n));
        }
        !s.is_punct(next, b"=>")
    }

    /// The throw at i is part of an expression.
    pub fn is_throw_expression(&self, i: usize) -> bool {
        let s = self.s;
        s.is_keyword(Some(i), b"throw")
            && s.prev_meaningful(i).is_some_and(|p| {
                !self.is_colon(p)
                    && !s.is_any_punct(Some(p), &[b";", b"{", b"}"])
                    && s.kind(p) != Kind::OpenTag
            })
    }

    fn edit(&mut self, left: usize, space: Vec<u8>) {
        let s = self.s;
        let old = match s.tokens().get(left + 1) {
            Some(t) if t.kind == Kind::Whitespace => t.value.as_slice(),
            _ => b"",
        };
        let is_taken = self.edits.iter().any(|&(taken, _)| taken == left);
        if old == space || is_taken || self.is_stuck {
            return;
        }
        while self.at < left {
            self.breaks += line_breaks(&s.at(self.at).value);
            self.at += 1;
        }
        while self.at > left {
            self.at -= 1;
            self.breaks -= line_breaks(&s.at(self.at).value);
        }
        // "if ($a) { } case 2:" gets a blank line from the case, but none from
        // the if: like PHP_CodeSniffer, stop at the third change in a row
        let first = left + self.breaks;
        let removed = first..first + line_breaks(old);
        let last_pass = self.pass - 1;
        self.is_stuck = removed.clone().any(|i| {
            let removal = self.removals.get(&i);
            removal.is_some_and(|&(count, pass)| count > 1 && pass == last_pass)
        });
        if self.is_stuck {
            return;
        }
        for i in removed {
            let removal = self.removals.entry(i).or_default();
            *removal = (removal.0 + 1, self.pass);
        }
        self.edits.push((left, space));
    }

    /// The line break that belongs to the line comment at i, and whether it is
    /// one that counts.
    fn own_break(&self, i: usize) -> (&[u8], bool) {
        let own = match self.s.tokens().get(i + 1).map(|t| t.value.as_slice()) {
            Some(v) if !self.s.at(i).is_line_comment() => &v[..0],
            Some(v) if v.starts_with(b"\r\n") => &v[..2],
            Some(v) if v.starts_with(b"\n") => &v[..1],
            _ => b"",
        };
        (own, own.ends_with(self.eol))
    }

    pub fn check_before(&mut self, i: usize) {
        let s = self.s;
        if self.is_case(i) && s.prev_meaningful(i).is_some_and(|p| self.opens_block(p)) {
            return;
        }
        let Some(mut before) = s.prev_non_whitespace(i) else {
            return;
        };
        let mut start = i;
        let mut first = before;
        if s.at(before).is_comment() {
            let Some(code) = s.prev_meaningful(before) else {
                return;
            };
            if breaks_between(s, code, before) + line_breaks(&s.at(before).value) == 0 {
                first = code;
            } else if breaks_between(s, before, i) == 1 {
                // the comment right above belongs to the statement
                start = comments_start(s, before);
                let Some(p) = s.prev_non_whitespace(start) else {
                    return;
                };
                (before, first) = (p, p);
            }
        }
        let required = match s.is_punct(Some(first), b"{") || self.opens_block(first) {
            true => AT_EDGE,
            false => AROUND,
        };
        let space = match start > before + 1 {
            true => s.at(before + 1).value.as_slice(),
            false => b"",
        };
        let (own, counts) = self.own_break(before);
        let rest = &space[own.len()..];
        let breaks = usize::from(counts)
            + rest
                .windows(self.eol.len())
                .filter(|part| *part == self.eol)
                .count();
        if breaks == required + 1 {
            return;
        }
        let mut lines: Vec<&[u8]> = rest.split_inclusive(|&c| c == b'\n').collect();
        if line_breaks(space) == 0 {
            lines.clear();
        }
        let kept = lines
            .iter()
            .rposition(|line| *line == self.eol)
            .map_or(0, |at| at + 1);
        let added = self.eol.repeat(required + 1 - usize::from(counts));
        let space = [own, &added, &lines[kept..].concat()].concat();
        self.edit(before, space);
    }

    pub fn check_after(&mut self, i: usize) {
        let s = self.s;
        let is_case = self.is_case(i);
        if is_case {
            let colon = (i + 1..s.len()).find(|&j| self.is_colon(j));
            let Some(colon) = colon else { return };
            if s.next_meaningful(colon).is_some_and(|n| self.is_case(n)) {
                return;
            }
        }
        let Some(mut end) = self.structure_end(i) else {
            return;
        };
        if let Some(next) = s
            .next_meaningful(end)
            .filter(|&n| s.is_punct(Some(n), b";"))
        {
            end = next;
        }
        let Some(mut after) = s.next_non_whitespace(end) else {
            return;
        };
        let ends_block = |p: usize| s.is_punct(Some(p), b"}") || (!is_case && self.is_case(p));
        let mut left = end;
        if s.at(after).is_comment() {
            let next = s.next_non_whitespace(after);
            match breaks_between(s, end, after) {
                0 => {
                    let Some(next) = next else { return };
                    (left, after) = (after, next);
                }
                1 => {
                    if let Some(next) = next.filter(|&n| ends_block(n)) {
                        (end, left, after) = (after, after, next);
                    }
                }
                _ => {}
            }
        }
        let required = if ends_block(after) { AT_EDGE } else { AROUND };
        if breaks_between(s, end, after) == required + 1 {
            return;
        }
        // Slevomat takes each comment on the line of the statement for one with a line break
        let (own, counts) = self.own_break(left);
        let added = match left == end {
            true => required + 1 - usize::from(counts),
            false => required,
        };
        let space = match after > left + 1 {
            true => s.at(left + 1).value.as_slice(),
            false => b"",
        };
        let indent = match space.iter().rposition(|&c| c == b'\n') {
            Some(at) => &space[at + 1..],
            None => space,
        };
        let space = [own, &self.eol.repeat(added), indent].concat();
        self.edit(left, space);
    }

    fn structure_end(&self, i: usize) -> Option<usize> {
        let s = self.s;
        match s.at(i).value.to_ascii_lowercase().as_slice() {
            b"if" => {
                condition(s, i)?;
                let mut end = braces(s, i)?.1;
                while let Some(next) = s.next_meaningful(end) {
                    if s.is_keyword(Some(next), b"else") {
                        return Some(braces(s, next)?.1);
                    }
                    if !s.is_keyword(Some(next), b"elseif") {
                        break;
                    }
                    end = braces(s, next)?.1;
                }
                Some(end)
            }
            b"do" => {
                let end = braces(s, i)?.1;
                let (_, close) = condition(s, s.next_meaningful(end)?)?;
                semicolon(s, close)
            }
            b"try" => {
                let mut end = braces(s, i)?.1;
                while let Some(next) = s
                    .next_meaningful(end)
                    .filter(|&n| s.is_any_keyword(Some(n), &[b"catch", b"finally"]))
                {
                    end = braces(s, next)?.1;
                }
                Some(end)
            }
            b"while" | b"for" | b"foreach" | b"switch" => body_end(s, i),
            b"case" | b"default" => self.case_end(i),
            _ => semicolon(s, i),
        }
    }

    /// The last token before the next case or the end of the switch.
    fn case_end(&self, i: usize) -> Option<usize> {
        let s = self.s;
        let switch = (0..i).rev().find(|&j| s.is_keyword(Some(j), b"switch"))?;
        let switch_end = body_end(s, switch).filter(|&end| end > i)?;
        // no case is found after another switch in this one
        let next = (i + 1..switch_end)
            .take_while(|&j| !s.is_keyword(Some(j), b"switch"))
            .find(|&j| self.is_case(j));
        let Some(next) = next else {
            return s.prev_non_whitespace(switch_end);
        };
        let end = s.prev_non_whitespace(next)?;
        if s.at(end).is_comment() && breaks_between(s, end, next) == 1 {
            return s.prev_non_whitespace(end);
        }
        Some(end)
    }
}

/// The first of the comments that stand line by line up to the one at i.
fn comments_start(s: &Stream, i: usize) -> usize {
    let mut start = i;
    if s.kind(i) == Kind::DocComment {
        return start;
    }
    while let Some(before) = (0..start).rev().find(|&j| s.kind(j) == Kind::Comment)
        && breaks_between(s, before, start) == 1
    {
        start = before;
    }
    start
}
