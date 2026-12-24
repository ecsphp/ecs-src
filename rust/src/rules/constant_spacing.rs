use crate::calls::relex;
use crate::class_statements::{
    ClassStatement, StatementKind, class_statements, is_closure, is_member_modifier,
};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{is_annotation, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Leaves at most one blank line between constants, and puts one before a constant with a comment or an attribute.
pub struct ConstantSpacing;

impl Fixer for ConstantSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ConstantSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        space_statements(s, StatementKind::Const)
    }
}

/// Sets the blank lines after the constants, enum cases or properties.
pub(super) fn space_statements(s: &mut Stream, kind: StatementKind) -> bool {
    let eol = line_end(s);
    let mut spaces = Vec::new();
    let mut skipped = None;
    for body in class_statements(s) {
        for statement in body.iter().filter(|m| m.kind == kind) {
            if skipped == Some(statement.key) {
                continue;
            }
            spaces.extend(space_after(s, &body, statement, eol).into_iter().flatten());
            if kind == StatementKind::Property {
                skipped = next_outside(s, &body, statement);
            }
        }
    }
    for (i, space) in &spaces {
        s.set_value(*i, space.as_slice());
    }
    if !spaces.is_empty() {
        relex(s);
    }
    !spaces.is_empty()
}

/// The tokens behind the statement and their new values, None to leave them.
fn space_after(
    s: &Stream,
    body: &[ClassStatement],
    statement: &ClassStatement,
    eol: &[u8],
) -> Option<Vec<(usize, Vec<u8>)>> {
    let i = (statement.end..s.len()).find(|&i| s.at(i).has_newline())?;
    if s.kind(i) != Kind::Whitespace {
        return None;
    }
    let space = &s.at(i).value;
    let line_end = space.iter().position(|&c| c == b'\n')? + 1;
    // Slevomat skips the first token of the next line
    let from = if line_end < space.len() { i + 1 } else { i + 2 };
    let member = body.iter().find(|m| m.key >= from)?;
    if member.kind == StatementKind::Method {
        return None;
    }
    let next = (from..=member.key).find(|&j| starts_member(s, j))?;
    if !is_spaced(s, next, member, statement.kind) {
        return None;
    }

    let newlines = |j: usize| s.at(j).value.iter().filter(|&&c| c == b'\n').count();
    let blank_lines = (i..next).map(newlines).sum::<usize>() - 1;
    let is_documented = s.at(next).is_comment() || s.kind(next) == Kind::AttributeStart;
    if blank_lines > 1 {
        // Slevomat removes all between the line ends, comments too
        let last = (i..next).rfind(|&j| s.at(j).has_newline())?;
        let mut spaces = vec![(i, [&space[..line_end], eol].concat())];
        spaces.extend((i + 1..last).map(|j| (j, Vec::new())));
        let value = &s.at(last).value;
        let indent = value[value.iter().rposition(|&c| c == b'\n')? + 1..].to_vec();
        if last == i {
            spaces[0].1.extend(indent);
        } else {
            spaces.push((last, indent));
        }
        Some(spaces)
    } else if blank_lines == 0 && is_documented {
        Some(vec![(
            i,
            [&space[..line_end], eol, &space[line_end..]].concat(),
        )])
    } else {
        None
    }
}

/// The variable after the last member of the class. Slevomat goes on behind it,
/// so when that is the property of another class, it gets no blank line.
fn next_outside(s: &Stream, body: &[ClassStatement], statement: &ClassStatement) -> Option<usize> {
    let line_end = (statement.end..s.len()).find(|&i| s.at(i).has_newline())?;
    if body.iter().any(|m| m.key > line_end) {
        return None;
    }
    (line_end + 1..s.len())
        .find(|&i| {
            s.kind(i) == Kind::Variable
                || s.is_any_keyword(Some(i), &[b"function", b"const", b"use"])
        })
        .filter(|&i| s.kind(i) == Kind::Variable)
}

fn starts_member(s: &Stream, i: usize) -> bool {
    match s.kind(i) {
        Kind::Comment => !is_annotation(&s.at(i).value),
        Kind::DocComment | Kind::AttributeStart => true,
        _ => is_member_modifier(s, i) || s.is_any_keyword(Some(i), &[b"const", b"use", b"case"]),
    }
}

/// Whether the sniff looks at the space before next, which starts the member.
fn is_spaced(s: &Stream, next: usize, member: &ClassStatement, kind: StatementKind) -> bool {
    let is_function = |i: usize| s.is_keyword(Some(i), b"function") && !is_closure(s, i);
    if kind == StatementKind::Property {
        return (next + 1..s.len())
            .find(|&i| is_function(i) || s.kind(i) == Kind::Variable)
            .is_some_and(|i| s.kind(i) == Kind::Variable);
    }
    if member.kind == kind || next != member.key {
        return member.kind == kind;
    }
    if kind == StatementKind::EnumCase {
        return (next + 1..s.len())
            .find(|&i| {
                is_function(i)
                    || s.kind(i) == Kind::Variable
                    || s.is_any_keyword(Some(i), &[b"case", b"const", b"use"])
            })
            .is_some_and(|i| s.is_keyword(Some(i), b"case"));
    }
    // after a trait or an enum case, the member behind it counts
    (next + 1..s.len())
        .find(|&i| {
            is_function(i)
                || s.kind(i) == Kind::Variable
                || s.is_any_keyword(Some(i), &[b"const", b"use"])
        })
        .is_some_and(|i| s.is_keyword(Some(i), b"const"))
}
