//! The checks of class declarations that several sniffs share.

use crate::phpcs_file::{PhpcsFile, spaces, trim};
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_functions::INDENT;
use crate::phpcs_report::{Report, text};
use crate::token::Kind;

/// A class, interface, trait or enum.
pub struct Class {
    pub keyword: usize,
    /// The "{" of the body.
    pub open: usize,
    /// The parentheses of the arguments of an anonymous class.
    pub arguments: Option<(usize, usize)>,
    /// Columns that the names of a list over several lines are indented by.
    pub indent: usize,
    is_anonymous: bool,
}

impl Class {
    /// The class of the keyword at i, unless it is anonymous.
    pub fn named_at(f: &PhpcsFile, i: usize) -> Option<Self> {
        let next = f.next_effective(i + 1)?;
        if f.is_keyword(i, b"enum") {
            if f.kind(next) != Kind::Ident {
                return None;
            }
        } else if !f.is_class_like(i) || f.is(next, b":") || f.is_anonymous_class(i) {
            return None;
        }
        let mut prev = f.prev_effective(i);
        while let Some(p) = prev.filter(|&p| f.kind(p) == Kind::AttributeEnd) {
            prev = f.prev_effective(f.partner(p)?);
        }
        if f.is_keyword(prev, b"readonly") {
            prev = prev.and_then(|p| f.prev_effective(p));
        }
        if f.is_any_keyword(prev, &[b"new", b"function", b"const"]) || f.is_member_access(prev) {
            return None;
        }
        let mut j = i + 1;
        while j < f.len() {
            if f.is(j, b"{") {
                f.closer(j)?;
                return Some(Class {
                    keyword: i,
                    open: j,
                    arguments: None,
                    indent: INDENT,
                    is_anonymous: false,
                });
            }
            if f.is(j, b"(") {
                j = f.closer(j)?;
            } else if f.is_any(j, &[b";", b"}"])
                || f.is_class_like(j)
                || f.is_keyword(j, b"function")
            {
                return None;
            }
            j += 1;
        }
        None
    }

    pub fn anonymous_at(f: &PhpcsFile, i: usize) -> Option<Self> {
        if !f.is_anonymous_class(i) {
            return None;
        }
        let paren = f.next_effective(i + 1).filter(|&open| f.is(open, b"("));
        Some(Class {
            keyword: i,
            open: f.partner(f.scope_closer(i)?)?,
            arguments: paren.and_then(|open| Some((open, f.closer(open)?))),
            indent: INDENT,
            is_anonymous: true,
        })
    }
}

/// The token at i is a "phpcs:ignore" comment.
pub fn is_ignore(f: &PhpcsFile, i: usize) -> bool {
    let v = f.content(i).to_ascii_lowercase();
    let start = v.iter().position(|c| !b" \t/*#".contains(c));
    let v = &v[start.unwrap_or(0)..];
    let v = v.strip_prefix(b"@").unwrap_or(v);
    f.is_annotation(i) && v.starts_with(b"phpcs:ignore") && !v.starts_with(b"phpcs:ignorefile")
}

/// A "phpcs:ignore" behind the "{" stays there.
pub fn report_brace(f: &PhpcsFile, class: &Class, report: &mut Report) {
    let next = f.next_non_space(class.open + 1);
    if f.content(class.open + 1) != f.eol && next.is_some_and(|i| is_ignore(f, i)) {
        let kind = text(f, class.keyword).to_lowercase();
        let message = format!("Opening {kind} brace must be on a line by itself");
        report.add(class.open, "OpenBraceNotAlone", message);
    }
}

/// Puts the "{" alone on the next line, below the start of the declaration.
pub fn place_brace(f: &PhpcsFixer, class: &Class) {
    let open = class.open;
    let last = f.prev_non_space(open).unwrap_or(0);
    let distance = f.line(open) - f.line(last);
    if distance == 0 {
        f.changeset(|| {
            if f.is_space(open - 1) {
                f.clear(open - 1);
            }
            f.prepend(open, f.eol);
        });
        return;
    }
    if distance > 1 {
        f.changeset(|| (last + 1..open).rev().for_each(|i| f.clear(i)));
        return;
    }
    if open + 1 < f.len()
        && f.content(open + 1) != f.eol
        && !f.next_non_space(open + 1).is_some_and(|i| is_ignore(f, i))
    {
        f.append(open, f.eol);
    }
    if !f.is_space(open - 1) {
        return;
    }
    let found = if f.content(open - 1) == f.eol {
        0
    } else {
        f.length(open - 1)
    };
    let indent = f.column(f.first_text_on_line(class.keyword)) - 1;
    if found == indent {
        return;
    }
    if found == 0 {
        f.prepend(open, &spaces(indent));
    } else {
        f.replace(open - 1, spaces(indent));
    }
}

/// PSR2's ClassDeclarationSniff::processOpen: the spaces between the words of the
/// declaration, and one interface per line once they take several.
pub fn space_declaration(f: &PhpcsFixer, class: &Class) {
    let keyword = class.keyword;
    space_after_modifier(f, keyword);
    let name = if class.is_anonymous {
        None
    } else {
        f.next(keyword, |i| {
            f.kind(i) == Kind::Ident && !f.orig(i).contains(&b'\\')
        })
    };
    let brace_is_next = class.is_anonymous
        && f.next_non_space(keyword + 1) == Some(class.open)
        && f.line(class.open) > f.line(keyword);
    if !brace_is_next {
        if !f.is_space(keyword + 1) {
            f.append(keyword, b" ");
        } else if f.length(keyword + 1) != 1 || f.line(keyword + 2) != f.line(keyword) {
            f.replace(keyword + 1, b" ");
        }
    }
    if let Some(name) = name
        && name + 2 < f.len()
        && f.line(name + 2) == f.line(name)
        && f.content(name + 1).len() != 1
    {
        f.replace(name + 1, b" ");
    }

    let before = class.arguments.map_or(keyword, |(_, close)| close);
    for word in [&b"extends"[..], b"implements"] {
        if let Some(i) = (before + 1..class.open).find(|&i| f.is_keyword(i, word)) {
            move_to_line_of(f, i, before);
        }
    }
    let start = name.unwrap_or(before);
    space_parents(f, class, start);
}

/// One space between "final" and "class".
fn space_after_modifier(f: &PhpcsFixer, keyword: usize) {
    let Some(prev) = f.prev_effective(keyword) else {
        return;
    };
    if !f.is_any_keyword(prev, &[b"abstract", b"final", b"readonly"])
        || f.prev_non_space(keyword) != Some(prev)
    {
        return;
    }
    let breaks = f.line(prev) != f.line(keyword);
    if !breaks && !f.is_space(keyword - 1) {
        f.prepend(keyword, b" ");
    } else if breaks || f.length(keyword - 1) != 1 {
        f.changeset(|| (prev + 1..keyword).rev().for_each(|i| f.replace(i, b" ")));
    }
}

/// Moves the "extends" or "implements" at i to the line of before.
fn move_to_line_of(f: &PhpcsFixer, i: usize, before: usize) {
    if f.line(i) == f.line(before) {
        if f.length(i - 1) != 1 {
            f.replace(i - 1, b" ");
        }
        return;
    }
    f.changeset(|| {
        let mut comments = Vec::new();
        for j in before + 1..i {
            let is_comment = f.is_plain_comment(j);
            if is_comment {
                comments.extend([b" ", trim(f.content(j))].concat());
            }
            if is_comment || f.is_space(j) {
                f.replace(j, b" ");
            }
        }
        f.append(before, b" ");
        if !comments.is_empty() {
            let next = f.next(i, |j| f.line(j) != f.line(i));
            let last = next.unwrap_or(f.len()) - 1;
            f.prepend(last, &comments);
        }
    });
}

/// The spaces around the names after "extends" and "implements".
fn space_parents(f: &PhpcsFixer, class: &Class, start: usize) {
    let (keyword, open) = (class.keyword, class.open);
    let list = if f.is_keyword(keyword, b"interface") {
        &b"extends"[..]
    } else {
        b"implements"
    };
    let first = (keyword + 1..open).find(|&i| f.is_keyword(i, list));
    let last = f.prev_effective(open).unwrap_or(0);
    let spans_lines = first.is_some_and(|first| f.line(last) != f.line(first));
    let before_class = f.prev(keyword, |i| i > 0 && f.line(i) != f.line(keyword));
    let base = before_class
        .filter(|&i| f.is_space(i + 1))
        .map_or(0, |i| f.length(i + 1));

    let names: Vec<usize> = (start + 2..open - 1)
        .filter(|&i| f.kind(i) == Kind::Ident || f.is_keyword(i, list))
        .collect();
    let mut list_start = None;
    let mut comma = None;
    for (n, &name) in names.iter().enumerate() {
        if f.is_keyword(name, list) {
            list_start = Some(name);
            continue;
        }
        if let Some(list_start) = list_start.filter(|_| spans_lines) {
            place_parent(f, name, list_start, base + class.indent);
        } else if f.is(name - 1, b",") {
            if let Some(comma) = comma {
                f.prepend(comma + 1, b" ");
            }
        } else {
            let last = f.prev_non_space(name).map_or(0, |last| last + 1);
            let space: Vec<u8> = (last..name).flat_map(|i| f.content(i).to_vec()).collect();
            if space != b" " {
                if f.is_space(name - 1) {
                    f.changeset(|| (last..name).rev().for_each(|i| f.replace(i, b" ")));
                } else {
                    f.append(name - 1, b" ");
                }
            }
        }
        if list_start.is_none() || f.is(name + 1, b",") {
            comma = Some(name + 1);
            continue;
        }
        if n + 1 != names.len() && !f.is_keyword(name + 2, list) {
            f.clear(name + 1);
        }
        comma = f.next(name, |i| f.is(i, b","));
    }
}

/// Puts the interface on its own line.
fn place_parent(f: &PhpcsFixer, name: usize, list_start: usize, indent: usize) {
    let prev = f.prev_non_space(name).unwrap_or(0);
    let distance = f.line(name) - f.line(prev);
    let is_comment = matches!(f.kind(prev), Kind::Comment | Kind::DocComment);
    let is_misplaced = if prev == list_start {
        distance != 1
    } else {
        distance == 0 || (!is_comment && distance != 1)
    };
    if is_misplaced {
        f.changeset(|| {
            (prev + 1..name).for_each(|i| f.clear(i));
            f.append(prev, f.eol);
        });
        return;
    }
    let Some(space) = f.prev(name, |i| f.is_space(i)) else {
        return;
    };
    let found = if f.line(space) == f.line(name) {
        f.length(space)
    } else {
        0
    };
    if found == indent {
        return;
    }
    if found == 0 {
        f.append(space, &spaces(indent));
    } else {
        f.replace(space, spaces(indent));
    }
}

/// Puts the "}" on the line after the last member.
pub fn place_closer(f: &PhpcsFixer, open: usize) {
    let Some(close) = f.closer(open) else {
        return;
    };
    let last = f.prev_non_space(close).unwrap_or(open);
    if last == open || f.line(last) + 1 == f.line(close) {
        return;
    }
    f.changeset(|| {
        for i in (last + 1..close).take_while(|&i| f.line(i) != f.line(close)) {
            f.clear(i);
        }
        if !f.content(last).ends_with(f.eol) {
            f.append(last, f.eol);
        }
    });
}
