//! The checks of function declarations that several sniffs share.

use crate::phpcs_file::{DocPart, PhpcsFile, ltrim, spaces};
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_report::Report;
use crate::token::Kind;

/// Columns that an indent takes.
pub const INDENT: usize = 4;

/// A function or closure.
pub struct Function {
    pub keyword: usize,
    /// The parentheses of the parameters.
    pub open: usize,
    pub close: usize,
    /// The "{" of the body.
    pub body: Option<usize>,
    /// The "use" of a closure.
    pub captures: Option<usize>,
    pub is_closure: bool,
}

impl Function {
    /// The function of the keyword at i.
    pub fn at(f: &PhpcsFile, i: usize) -> Option<Self> {
        if !f.is_keyword(i, b"function") {
            return None;
        }
        let open = f.next(i + 1, |j| f.is_any(j, &[b"(", b";", b"{", b"}"]))?;
        let close = f.closer(open).filter(|_| f.is(open, b"("))?;
        let mut captures = None;
        let mut body = None;
        let mut j = close + 1;
        while j < f.len() && !f.is_any(j, &[b";", b"}", b")"]) {
            if f.is(j, b"{") {
                body = Some(j).filter(|&j| f.closer(j).is_some());
                break;
            }
            if f.is_keyword(j, b"use") && captures.is_none() {
                captures = Some(j);
            } else if f.is_any(j, &[b"(", b"["]) {
                let Some(close) = f.closer(j) else {
                    break;
                };
                j = close;
            }
            j += 1;
        }
        let is_closure = f.is_closure(i) && body.is_some();
        Some(Function {
            keyword: i,
            open,
            close,
            body,
            captures: captures.filter(|_| is_closure),
            is_closure,
        })
    }

    /// The parentheses of the "use".
    pub fn capture_parens(&self, f: &PhpcsFile) -> Option<(usize, usize)> {
        let open = f.next_effective(self.captures? + 1)?;
        let close = f.closer(open).filter(|_| f.is(open, b"("))?;
        Some((open, close))
    }

    pub fn spans_lines(&self, f: &PhpcsFile) -> bool {
        let differs = |(open, close)| f.line(open) != f.line(close);
        differs((self.open, self.close)) || self.capture_parens(f).is_some_and(differs)
    }
}

/// One space after "function" and around "use", none before the parentheses.
pub fn space_head(f: &PhpcsFixer, function: &Function) {
    let keyword = function.keyword;
    one_space_after(f, keyword);
    let name = f.prev_effective(function.open);
    if !function.is_closure && name != Some(keyword) && !f.is(name, b"&") {
        if f.is_space(function.open - 1) {
            f.clear(function.open - 1);
        }
        if function.body.is_none()
            && let Some(end) = f.next(function.close, |j| f.is(j, b";"))
            && f.is_space(end - 1)
        {
            f.clear(end - 1);
        }
    }
    if let Some(captures) = function.captures {
        one_space_after(f, captures);
        if !f.is_space(captures - 1) {
            f.prepend(captures, b" ");
        } else if f.length(captures - 1) != 1 {
            f.replace(captures - 1, b" ");
        }
    }
}

fn one_space_after(f: &PhpcsFixer, i: usize) {
    if !f.is_space(i + 1) {
        f.append(i, b" ");
    } else if f.length(i + 1) != 1 {
        f.replace(i + 1, b" ");
    }
}

/// Reports a comment between the function and the line of its brace.
pub fn report_brace_spacing(f: &PhpcsFile, function: &Function, report: &mut Report) {
    let Some(open) = function.body else {
        return;
    };
    let prev = f.prev_effective(open).unwrap_or(function.close);
    let distance = f.line(open) - f.line(prev);
    if distance > 1 && f.prev_non_space(open) != Some(prev) {
        let message = format!(
            "Opening brace should be on the line after the declaration; found {} blank line(s)",
            distance - 1
        );
        report.add(open, "BraceSpacing", message);
    }
}

/// The brace of a function on the next line, that of a closure on the same one.
pub fn place_brace(f: &PhpcsFixer, function: &Function) {
    match function.body {
        Some(open) if function.is_closure => brace_on_same_line(f, open),
        Some(open) => brace_on_next_line(f, function, open),
        None => {}
    }
}

fn brace_on_same_line(f: &PhpcsFixer, open: usize) {
    let prev = f.prev_effective(open).unwrap_or(0);
    let line = f.line(open);
    if f.line(prev) < line {
        f.changeset(|| {
            f.append(prev, b" {");
            f.clear(open);
            if open + 2 < f.len() && f.is_space(open + 1) && f.line(open + 2) > line {
                f.clear(open + 1);
                if f.is_space(open - 1) && f.line(open - 1) == line && f.line(open - 2) < line {
                    f.clear(open - 1);
                }
            }
        });
    }
    break_after_brace(f, open, true);
    if f.line(prev) < line {
        return;
    }
    if !f.is_space(open - 1) {
        f.prepend(open, b" ");
    } else if f.length(open - 1) != 1 || f.orig(open - 1) == b"\t" {
        f.replace(open - 1, b" ");
    }
}

fn brace_on_next_line(f: &PhpcsFixer, function: &Function, open: usize) {
    let line = f.line(open);
    let prev = f.prev_effective(open).unwrap_or(0).max(function.close);
    let distance = line - f.line(prev);
    if distance == 0 {
        let next = f.next(open + 1, |j| f.line(j) != line);
        let is_annotated = (open + 1..next.unwrap_or(0)).any(|j| f.is_annotation(j));
        f.changeset(|| {
            if let Some(next) = next.filter(|_| is_annotated) {
                f.clear(open);
                f.prepend(next, &[b"{", f.eol].concat());
            } else {
                if f.is_space(open - 1) {
                    f.clear(open - 1);
                }
                f.prepend(open, f.eol);
            }
        });
    } else if distance > 1 && f.prev_non_space(open) == Some(prev) {
        f.changeset(|| {
            for i in (prev + 1..=open).rev() {
                if f.line(i) != line {
                    f.clear(i);
                } else if f.column(i) == 1 {
                    f.prepend(i, f.eol);
                }
            }
        });
    }
    break_after_brace(f, open, false);
    if distance == 1 {
        let indent = f.column(f.first_text_on_line(function.keyword)) - 1;
        indent_brace(f, open, indent);
    }
}

/// Indents the brace, which is the first on its line.
fn indent_brace(f: &PhpcsFixer, open: usize, indent: usize) {
    match f.column(open) - 1 {
        found if found == indent => {}
        0 => f.prepend(open, &spaces(indent)),
        _ => f.replace(open - 1, spaces(indent)),
    }
}

fn break_after_brace(f: &PhpcsFixer, open: usize, allows_close_tag: bool) {
    let Some(next) = f.next(open + 1, |j| !f.is_space(j) && !f.is_annotation(j)) else {
        return;
    };
    let is_allowed = allows_close_tag && f.kind(next) == Kind::CloseTag;
    if f.line(next) == f.line(open) && f.closer(open) != Some(next) && !is_allowed {
        f.append(open, f.eol);
    }
}

/// Indents the parameters on lines of their own and puts ") {" on one line.
pub fn lay_out_parameters(f: &PhpcsFixer, function: &Function, indent: usize) {
    let captures = function.capture_parens(f);
    break_before_closer(f, function.close);
    if let Some((_, close)) = captures {
        break_before_closer(f, close);
    }
    let close = captures.map_or(function.close, |(_, close)| close);
    let parens = (function.open, function.close);
    indent_parameters(f, function.keyword, parens, close, indent);

    let Some(open) = function.body else {
        return;
    };
    let line = f.line(open);
    let prev = f.prev_effective(open).unwrap_or(0).max(close);
    if line != f.line(close) && f.line(prev) != line {
        f.changeset(|| {
            f.append(prev, b" {");
            let prev = f.prev_non_space(open).unwrap_or(0).max(close);
            let next = f.next_non_space(open + 1);
            if let Some(next) = next.filter(|&next| f.line(prev) < line && f.line(next) > line) {
                for i in (prev + 1..next).filter(|&i| f.line(i) == line) {
                    f.clear(i);
                }
            } else {
                f.clear(open);
                if next.is_some_and(|next| f.line(next) == line && open + 1 != next) {
                    f.clear(open + 1);
                }
            }
        });
    } else if !f.is_space(open - 1) {
        f.prepend(open, b" ");
    } else if f.content(open - 1).len() != 1 {
        f.replace(open - 1, b" ");
    }
}

/// Moves the ")" of parentheses over several lines to its own line.
pub fn break_before_closer(f: &PhpcsFixer, close: usize) {
    let prev = f.prev_non_space(close).unwrap_or(0);
    let open = f.partner(close).unwrap_or(close);
    if f.line(close) != f.line(open) && f.line(prev) == f.line(close) {
        f.prepend(close, f.eol);
    }
}

/// Indents each line between the parentheses one level deeper than the line of
/// the keyword, up to last, which can be the ")" of a "use".
pub fn indent_parameters(
    f: &PhpcsFixer,
    keyword: usize,
    (open, close): (usize, usize),
    last: usize,
    indent: usize,
) {
    let start = f.first_on_line(keyword);
    let base = if f.is_space(start) {
        f.length(start)
    } else {
        0
    };
    let mut line = f.line(open);
    let mut i = open + 1;
    while i < last {
        if f.line(i) != line {
            line = f.line(i);
            let is_closer = i == close || (f.is_space(i) && (i + 1 == last || i + 1 == close));
            indent_line(f, i, if is_closer { base } else { base + indent });
        }
        let end = if f.is(i, b"(") && !f.is_keyword(f.prev_effective(i), b"use")
            || f.kind(i) == Kind::AttributeStart
        {
            f.closer(i)
        } else {
            f.array_brackets(i).map(|(_, close)| close)
        };
        if let Some(end) = end {
            i = end;
            line = f.line(end);
        }
        i += 1;
    }
}

/// Indents the line that starts with the token at i.
fn indent_line(f: &PhpcsFixer, i: usize, mut indent: usize) {
    let is_comment = f.kind(i) == Kind::Comment;
    let mut found = 0;
    if f.is_space(i) {
        if f.line(i) != f.line(i + 1) {
            f.clear(i);
            return;
        }
        found = f.length(i);
    } else if f.doc(i) == Some(DocPart::Space) {
        found = f.length(i);
        indent += 1;
    } else if is_comment && f.kind(i - 1) == Kind::Comment {
        let text = ltrim(f.content(i));
        if text.is_empty() {
            return;
        }
        found = f.content(i).len() - text.len();
        if text[0] == b'*' {
            indent += 1;
        } else if found >= indent {
            return;
        }
    }
    if found == indent {
        return;
    }
    if found == 0 {
        f.prepend(i, &spaces(indent));
    } else if is_comment {
        f.replace(i, [&spaces(indent), ltrim(f.content(i))].concat());
    } else {
        f.replace(i, spaces(indent));
    }
}

/// Puts the first and each other argument on a line of its own.
pub fn break_after_commas(f: &PhpcsFixer, open: usize, skips_braces: bool) {
    let Some(close) = f.closer(open) else {
        return;
    };
    let breaks_after = |i: usize| {
        f.next_effective(i + 1)
            .is_some_and(|n| f.line(n) != f.line(i))
    };
    if f.line(open) != f.line(close) && !breaks_after(open) {
        f.append(open, f.eol);
    }
    let mut i = open + 1;
    while i < close {
        let is_nested = f.is_any(i, &[b"(", b"["])
            || f.kind(i) == Kind::AttributeStart
            || (skips_braces && f.is(i, b"{"));
        if is_nested && let Some(close) = f.closer(i) {
            i = close;
        } else if f.is(i, b",") && !breaks_after(i) {
            f.append(i, f.eol);
        }
        i += 1;
    }
}

/// An argument or the ")" starts a line that the ones before do not. A call can
/// name its arguments.
pub fn has_argument_on_next_line(f: &PhpcsFile, start: usize, open: usize, is_call: bool) -> bool {
    let Some(close) = f.closer(open) else {
        return false;
    };
    let first = f.next_effective(open + 1).unwrap_or(close);
    if f.line(first) != f.line(start) {
        return true;
    }
    let mut from = open + 1;
    loop {
        let end = if is_call {
            f.scopes().end_of_argument(f, from)
        } else {
            f.scopes().end_of_statement(f, from)
        };
        let Some(next) = f.next_effective(end + 1).filter(|&next| next < close) else {
            return false;
        };
        if f.line(next) != f.line(end) {
            return true;
        }
        if !f.is(end, b",") {
            return false;
        }
        from = next;
    }
}
