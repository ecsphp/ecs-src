//! The checks of function calls that PEAR's and PSR2's sniffs share.

use crate::phpcs_file::{DocPart, PhpcsFile, find, ltrim, spaces};
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_functions::INDENT;
use crate::token::Kind;

/// The names that are called, with their "(".
pub fn calls(f: &PhpcsFile) -> Vec<(usize, usize)> {
    let is_callee = |&i: &usize| match f.kind(i) {
        Kind::Ident | Kind::Variable => true,
        Kind::Keyword => {
            f.is_any_keyword(
                i,
                &[
                    b"include",
                    b"include_once",
                    b"require",
                    b"require_once",
                    b"isset",
                    b"unset",
                    b"empty",
                    b"static",
                ],
            ) || is_new_class(f, i)
        }
        _ => f.is_any(i, &[b")", b"]"]) || (f.is(i, b"}") && body_closer(f, i).is_none()),
    };
    let call = |i: usize| {
        let open = f.next_effective(i + 1).filter(|&open| f.is(open, b"("))?;
        f.closer(open)?;
        let before = f.prev(i, |j| !f.is_empty(j) && !f.is(j, b"&"));
        (!f.is_keyword(before, b"function")).then_some((i, open))
    };
    (0..f.len()).filter(is_callee).filter_map(call).collect()
}

/// The "class" of "new #[A] readonly class".
fn is_new_class(f: &PhpcsFile, i: usize) -> bool {
    let mut prev = f.prev_effective(i);
    while let Some(p) = prev {
        if f.kind(p) == Kind::AttributeEnd {
            prev = f.partner(p).and_then(|open| f.prev_effective(open));
        } else if f.is_keyword(p, b"readonly") {
            prev = f.prev_effective(p);
        } else {
            break;
        }
    }
    f.is_keyword(i, b"class") && f.is_keyword(prev, b"new")
}

/// The end of the body that the token at i is an end of.
fn body_closer(f: &PhpcsFile, i: usize) -> Option<usize> {
    let has_owner = |open: usize| f.opens_body(open) && f.brace_owner(open).is_some();
    if f.is(i, b"}") {
        return f.partner(i).is_some_and(has_owner).then_some(i);
    }
    if f.is(i, b"{") && !has_owner(i) {
        return None;
    }
    f.scope_closer(i)
}

pub fn fix_call(
    f: &PhpcsFixer,
    i: usize,
    open: usize,
    spans_lines: bool,
    one_argument_per_line: bool,
) {
    let Some(close) = f.closer(open) else {
        return;
    };
    if !f.is_keyword(i, b"class") && i + 1 != open {
        f.changeset(|| {
            (i + 1..open).for_each(|j| f.clear(j));
            f.replace(open, b"(");
        });
    }
    if let Some(end) = f.next_non_space(close + 1).filter(|&j| f.is(j, b";"))
        && end > close + 1
    {
        f.changeset(|| {
            (close + 1..end).for_each(|j| f.clear(j));
            f.replace(close, b")");
        });
    }
    if spans_lines {
        fix_lines(f, i, (open, close), one_argument_per_line);
    } else if open + 1 != close {
        trim_arguments(f, open, close);
    }
}

/// Removes the space inside of the parentheses.
pub fn trim_arguments(f: &PhpcsFixer, open: usize, close: usize) {
    if f.is_space(open + 1) {
        f.clear(open + 1);
    }
    let last = f.prev_non_space(close).unwrap_or(open);
    if f.toks[last].heredoc {
        return;
    }
    if f.line(last) == f.line(close) {
        if f.is_space(close - 1) && f.length(close - 1) > 0 {
            f.clear(close - 1);
        }
        return;
    }
    f.changeset(|| {
        let mut closing = b")".to_vec();
        if let Some(end) = f.next_non_space(close + 1).filter(|&i| f.is(i, b";")) {
            closing.push(b';');
            (close + 1..=end).for_each(|i| f.clear(i));
        }
        let ends_block =
            |i: usize| f.kind(i) == Kind::Comment && find(f.content(i), b"*/").is_some();
        let before = f.prev(close, |i| !f.is_empty(i) || ends_block(i));
        f.append(before.unwrap_or(0), &closing);
        (last + 1..=close).for_each(|i| f.clear(i));
    });
}

/// The columns before the text of the line that the call starts on.
fn line_indent(f: &PhpcsFixer, i: usize) -> (usize, usize) {
    let mut first = f.first_text_on_line(i);
    let follows_string = |i: usize| i > 0 && f.is_constant_string(i) && f.is_constant_string(i - 1);
    if follows_string(first) {
        // a string over several lines
        let before = f.prev(first, |j| !f.is_constant_string(j)).unwrap_or(0);
        first = (f.first_on_line(before)..=before)
            .find(|&j| !f.is_empty(j))
            .unwrap_or(before + 1);
    }
    if f.kind(first) == Kind::InlineHtml || follows_string(first) {
        let content = f.content(first);
        return (first, content.len() - ltrim(content).len());
    }
    (first, f.column(first) - 1)
}

fn fix_lines(f: &PhpcsFixer, i: usize, (open, close): (usize, usize), one_argument_per_line: bool) {
    let (first, found) = line_indent(f, i);
    // the line gets a full indent too
    let base = found / INDENT * INDENT;
    if found != base {
        if f.kind(first) == Kind::InlineHtml {
            f.replace(first, [&spaces(base), ltrim(f.content(first))].concat());
        } else {
            f.replace(first - 1, spaces(base));
        }
    }
    let line_break = [f.eol, &spaces(found + INDENT)].concat();
    if f.next_effective(open + 1)
        .is_some_and(|next| f.line(next) == f.line(open))
    {
        f.append(open, &line_break);
    }
    let last = f.prev_non_space(close).unwrap_or(open);
    if f.line(last) == f.line(close) {
        f.prepend(close, &line_break);
    }
    let next = f.next_non_space(open + 1).unwrap_or(close);
    if f.line(next) > f.line(open) + 1 {
        f.changeset(|| {
            for j in (open + 1..next).filter(|&j| f.line(j) != f.line(open)) {
                if f.line(j) == f.line(next) {
                    break;
                }
                f.clear(j);
            }
        });
    }

    let end_of = |start: usize| f.scopes().end_of_argument(f, start);
    let mut argument = (0, 0);
    let mut line = 0;
    let mut j = f.next_effective(open + 1).unwrap_or(close);
    if f.is_space(j - 1) && f.line(j - 1) == f.line(j) {
        j -= 1;
    }
    for j in j..close {
        let mut is_inside = j > argument.0 && j < argument.1;
        if f.line(j) != line {
            line = f.line(j);
            let t = &f.toks[j];
            let continues_string = t.kind == Kind::String
                && f.kind(j - 1) == Kind::String
                && !f.toks[j - 1].heredoc
                && t.interpolated == f.toks[j - 1].interpolated;
            if t.heredoc || t.kind == Kind::InlineHtml || continues_string {
                continue;
            }
            let mut start = j;
            if line != f.line(open) {
                start = f.next_non_space(j).unwrap_or(close);
                if f.line(start) != line {
                    if !is_inside {
                        f.clear(j);
                    }
                    continue;
                }
                let mut indent = base + INDENT;
                if f.line(start) == f.line(close) {
                    is_inside = false;
                    indent = base;
                }
                let Some(found) = found_indent(f, j) else {
                    continue;
                };
                if found < indent || (!is_inside && found != indent) {
                    f.changeset(|| indent_line(f, j, found, indent));
                }
            }
            if !is_inside {
                argument = (start, end_of(start));
            }
        }
        if !is_inside
            && f.is(j, b",")
            && let Some(next) = f.next_effective(j + 1).filter(|&next| next < close)
        {
            if one_argument_per_line && f.line(j) == f.line(next) {
                f.changeset(|| {
                    for k in (j + 1..next).rev().take_while(|&k| f.is_space(k)) {
                        f.clear(k);
                    }
                    f.prepend(next, &line_break);
                });
            }
            argument = (next, end_of(next));
        }
    }
}

/// The indent of the line that starts with the token at i, None for a blank
/// line of a comment.
fn found_indent(f: &PhpcsFile, i: usize) -> Option<usize> {
    if f.is_space(i) || f.doc(i) == Some(DocPart::Space) {
        return Some(f.length(i));
    }
    if f.kind(i) == Kind::Comment && f.kind(i - 1) == Kind::Comment {
        let text = ltrim(f.content(i));
        return (!text.is_empty()).then(|| f.content(i).len() - text.len());
    }
    Some(0)
}

/// The line at i is one of a string, where an indent is text.
fn goes_on_with_text(f: &PhpcsFile, i: usize) -> bool {
    let is_string = f.kind(i) == Kind::String && i > 0 && f.kind(i - 1) == Kind::String;
    f.toks[i].heredoc || is_string
}

/// Indents the line, and those of the body that starts on it.
fn indent_line(f: &PhpcsFixer, i: usize, found: usize, indent: usize) {
    let (body, shift) = if found == 0 {
        f.prepend(i, &spaces(indent));
        (i, indent.cast_signed())
    } else {
        let mut line = spaces(indent);
        if f.kind(i) == Kind::Comment {
            line.extend_from_slice(ltrim(f.content(i)));
        }
        f.replace(i, line);
        (i + 1, indent.cast_signed() - found.cast_signed())
    };
    let Some(end) = body_closer(f, body) else {
        return;
    };
    // Fixer::changeCodeBlockIndent
    for j in (body..=end).take_while(|&j| j + 1 < f.len()) {
        if f.column(j) != 1 || f.line(j + 1) != f.line(j) || goes_on_with_text(f, j) {
            continue;
        }
        let mut line = spaces(shift.try_into().unwrap_or(0));
        if f.is_space(j) || f.doc(j) == Some(DocPart::Space) {
            let columns = f.length(j).cast_signed() + shift;
            line = spaces(columns.try_into().unwrap_or(0));
            line.extend_from_slice(ltrim(f.content(j)));
        } else {
            line.extend_from_slice(f.content(j));
        }
        f.replace(j, line);
    }
}
