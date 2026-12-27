use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::class_statements::{ClassStatement, class_statements, line_breaks};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{is_doc_block, line_end};
use crate::sniff_properties;
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Puts one blank line between class members of different kinds.
pub struct ClassMemberSpacing;

impl Fixer for ClassMemberSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ClassMemberSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let lines = sniff_properties::int_or_text(options, "linesCountBetweenMembers", 1);
        with_options(ClassMemberSpacing, lines, |&lines, s| fix_with(lines, s))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(1, s)
    }
}

/// Puts so many blank lines between the members.
fn fix_with(lines: i64, s: &mut Stream) -> bool {
    with_joined_space(s, |s| space_members(lines, s))
}

fn space_members(lines: i64, s: &mut Stream) -> bool {
    let eol = line_end(s);
    let mut spaces = Vec::new();
    for body in class_statements(s) {
        for pair in body.windows(2) {
            if pair[0].kind != pair[1].kind {
                spaces.extend(space_between(s, &pair[0], &pair[1], eol, lines));
            }
        }
    }
    spaces.sort_by_key(|&(end, _)| std::cmp::Reverse(end));
    let mut changed = false;
    for (end, space) in &spaces {
        changed |= set_space_after(s, *end, space);
    }
    if changed {
        relex(s);
    }
    changed
}

/// The last token of the first member or of the comment after it, and the space
/// to put behind it. None to leave it.
fn space_between(
    s: &Stream,
    prev: &ClassStatement,
    next: &ClassStatement,
    eol: &[u8],
    lines: i64,
) -> Option<(usize, Vec<u8>)> {
    let mut end = prev.end;
    let comment = s.next_non_whitespace(end)?;
    if is_inline_comment(s, comment) && line_breaks(s, end + 1, comment) <= 1 {
        end = comment;
    }
    let start = first_token(s, next, end)?;
    let first = s.next_non_whitespace(end)?;
    let breaks = line_breaks(s, end + 1, start);
    if breaks as i64 == lines + 1 || first > start || line_breaks(s, first, start) > 0 {
        return None;
    }
    let space = s.tokens()[end + 1..first]
        .first()
        .map_or(&b""[..], |t| &t.value);
    let after_break = |v: &[u8]| v.iter().position(|&c| c == b'\n').map_or(0, |p| p + 1);
    let is_line_comment = s.at(end).is_line_comment();
    let own = if is_line_comment {
        after_break(space)
    } else {
        0
    };
    // PHP_CodeSniffer sees each line of a comment with its line break as a token
    let line = match &s.at(end).value {
        _ if is_line_comment => &space[..own],
        v if end != prev.end => &v[..after_break(v)],
        _ => b"",
    };
    let count = if line.ends_with(eol) {
        lines
    } else {
        lines + 1
    };
    let count = count.max(0) as usize;
    let indent = space.iter().rposition(|&c| c == b'\n').map_or(0, |p| p + 1);
    let space = [&space[..own], &eol.repeat(count), &space[indent..]].concat();
    Some((end, space))
}

/// The first token of the member, with its attributes and comments.
fn first_token(s: &Stream, member: &ClassStatement, prev_end: usize) -> Option<usize> {
    let mut first = member.start;
    loop {
        if first <= prev_end {
            return s.next_non_whitespace(first);
        }
        let before = s.prev_non_whitespace(first)?;
        if let Some(start) = s.attribute_start_of(before) {
            first = start;
        } else if s.at(before).is_comment() && starts_line(s, before) {
            first = comment_start(s, before);
        } else {
            return Some(first);
        }
    }
}

/// No code is on the line where the comment at i ends.
fn starts_line(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i)
        .is_none_or(|p| line_breaks(s, p + 1, i + 1) > 0)
}

/// The first of the comments on consecutive lines that end at i.
fn comment_start(s: &Stream, i: usize) -> usize {
    let mut start = i;
    if !is_inline_comment(s, i) {
        return start;
    }
    while let Some(prev) = (0..start).rev().find(|&j| is_inline_comment(s, j))
        && line_breaks(s, prev + 1, start) == 1
    {
        start = prev;
    }
    start
}

fn is_inline_comment(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Comment && !is_doc_block(s.at(i))
}
