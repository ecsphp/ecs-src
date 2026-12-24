use crate::calls::relex;
use crate::class_statements::{
    ClassStatement, StatementKind, class_statements, is_closure, is_member_modifier, line_breaks,
};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{is_annotation, line_end};
use crate::sniff_properties::int;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        with_options(
            ConstantSpacing,
            LinesBefore::from_config(options),
            |o, s| space_statements(s, StatementKind::Const, o),
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        space_statements(s, StatementKind::Const, &LinesBefore::default())
    }
}

/// The blank lines before the next member: with a comment or an attribute,
/// without one, and after a member on several lines, where None is unset.
pub(super) struct LinesBefore {
    min_with_comment: i64,
    max_with_comment: i64,
    min_without_comment: i64,
    max_without_comment: i64,
    min_multiline: Option<i64>,
    max_multiline: Option<i64>,
}

impl Default for LinesBefore {
    fn default() -> Self {
        LinesBefore {
            min_with_comment: 1,
            max_with_comment: 1,
            min_without_comment: 0,
            max_without_comment: 1,
            min_multiline: None,
            max_multiline: None,
        }
    }
}

impl LinesBefore {
    pub(super) fn from_config(options: &Value) -> Self {
        let d = LinesBefore::default();
        let set = |key: &str| Some(int(options, key, -1)).filter(|&n| n >= 0);
        LinesBefore {
            min_with_comment: int(
                options,
                "minLinesCountBeforeWithComment",
                d.min_with_comment,
            ),
            max_with_comment: int(
                options,
                "maxLinesCountBeforeWithComment",
                d.max_with_comment,
            ),
            min_without_comment: int(
                options,
                "minLinesCountBeforeWithoutComment",
                d.min_without_comment,
            ),
            max_without_comment: int(
                options,
                "maxLinesCountBeforeWithoutComment",
                d.max_without_comment,
            ),
            min_multiline: set("minLinesCountBeforeMultiline"),
            max_multiline: set("maxLinesCountBeforeMultiline"),
        }
    }

    /// The fewest and the most blank lines after a member.
    fn range(&self, is_documented: bool, is_multiline: bool) -> (i64, i64) {
        let (mut min, mut max) = if is_documented {
            (self.min_with_comment, self.max_with_comment)
        } else {
            (self.min_without_comment, self.max_without_comment)
        };
        if let Some(lines) = self.min_multiline.filter(|_| is_multiline) {
            min = min.max(lines);
            max = min.max(max);
        }
        if let Some(lines) = self.max_multiline.filter(|_| is_multiline) {
            max = min.max(lines);
        }
        (min, max)
    }
}

/// Sets the blank lines after the constants, enum cases or properties.
pub(super) fn space_statements(s: &mut Stream, kind: StatementKind, lines: &LinesBefore) -> bool {
    let eol = line_end(s);
    let mut spaces = Vec::new();
    let mut skipped = None;
    for body in class_statements(s) {
        for statement in body.iter().filter(|m| m.kind == kind) {
            if skipped == Some(statement.key) {
                continue;
            }
            spaces.extend(
                space_after(s, &body, statement, eol, lines)
                    .into_iter()
                    .flatten(),
            );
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
    lines: &LinesBefore,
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

    let newlines = |j: usize| s.at(j).value.iter().filter(|&&c| c == b'\n').count() as i64;
    let blank_lines = (i..next).map(newlines).sum::<i64>() - 1;
    let is_documented = s.at(next).is_comment() || s.kind(next) == Kind::AttributeStart;
    let is_multiline = statement.kind != StatementKind::EnumCase
        && line_breaks(s, statement.key, statement.end) > 0;
    let (min, max) = lines.range(is_documented, is_multiline);
    let breaks = |n: i64| eol.repeat(n.max(0) as usize);
    if blank_lines >= min && blank_lines <= max {
        None
    } else if blank_lines > max {
        // Slevomat removes all between the line ends, comments too
        let last = (i..next).rfind(|&j| s.at(j).has_newline())?;
        let value = &s.at(last).value;
        let indent = value[value.iter().rposition(|&c| c == b'\n')? + 1..].to_vec();
        let mut spaces = vec![(i, [&space[..line_end], &breaks(max)].concat())];
        spaces.extend((i + 1..last).map(|j| (j, Vec::new())));
        if last == i {
            spaces[0].1.extend(indent);
        } else {
            spaces.push((last, indent));
        }
        Some(spaces)
    } else {
        let missing = breaks(min - blank_lines);
        Some(vec![(
            i,
            [&space[..line_end], &missing, &space[line_end..]].concat(),
        )])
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
                || s.is_any_keyword(Some(i), &[b"case", b"const", b"use"])
        })
        .is_some_and(|i| s.is_keyword(Some(i), b"const"))
}
