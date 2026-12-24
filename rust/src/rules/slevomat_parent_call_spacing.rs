use crate::array_items::opens_array;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::{after_last_break, line_breaks};
use crate::json::Value;
use crate::phpcs::line_end;
use crate::sniff_properties::int;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Puts a blank line before and after a call of a parent method.
pub struct ParentCallSpacing;

impl Fixer for ParentCallSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ParentCallSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let d = LinesCount::default();
        let lines = LinesCount {
            before: int(options, "linesCountBefore", d.before),
            before_first: int(options, "linesCountBeforeFirst", d.before_first),
            after: int(options, "linesCountAfter", d.after),
            after_last: int(options, "linesCountAfterLast", d.after_last),
        };
        with_options(ParentCallSpacing, lines, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&LinesCount::default(), s)
    }
}

/// The blank lines around a call: the first one in a block and the last one
/// have their own.
struct LinesCount {
    before: i64,
    before_first: i64,
    after: i64,
    after_last: i64,
}

impl Default for LinesCount {
    fn default() -> Self {
        LinesCount {
            before: 1,
            before_first: 0,
            after: 1,
            after_last: 0,
        }
    }
}

/// The line breaks that leave so many blank lines.
fn breaks(blank_lines: i64) -> usize {
    (blank_lines + 1).max(0) as usize
}

fn fix_with(lines: &LinesCount, s: &mut Stream) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if s.kind(i) == Kind::Ident
            && s.at(i).value.eq_ignore_ascii_case(b"parent")
            && is_class(s, i)
            && !is_inside(s, i)
            && !is_operand(s, i)
        {
            changed |= space_after(s, i, lines);
            changed |= space_before(s, i, lines);
        }
    }
    changed
}

/// The name is the parent class, not a method or the like called "parent".
fn is_class(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    if s.is_keyword(prev, b"new") {
        return true;
    }
    const DECLARES: &[&[u8]] = &[
        b"function",
        b"class",
        b"interface",
        b"trait",
        b"enum",
        b"case",
        b"extends",
        b"implements",
        b"const",
        b"use",
        b"namespace",
        b"goto",
    ];
    let is_name = s.is_any_punct(prev, &[b"->", b"?->", b"::", b"\\"])
        || s.is_any_keyword(prev, DECLARES)
        || s.is_punct(prev, b"&")
            && s.is_keyword(prev.and_then(|p| s.prev_meaningful(p)), b"function")
        || prev.is_some_and(|p| s.kind(p) == Kind::AttributeStart);
    !is_name && !s.is_any_punct(s.next_meaningful(i), &[b"(", b"=", b"\\"])
}

/// It is in parentheses, or in the closest array before it.
fn is_inside(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b")") {
            depth += 1;
        } else if s.is_punct(Some(j), b"(") {
            if depth == 0 {
                return true;
            }
            depth -= 1;
        }
    }
    let array = (0..i).rev().find(|&j| opens_array(s, j));
    array
        .and_then(|open| s.match_forward(open))
        .is_some_and(|close| close > i)
}

/// The call is a part of a statement that Slevomat leaves alone.
fn is_operand(s: &Stream, i: usize) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"=", b"&=", b"|=", b".=", b"/=", b"-=", b"**=", b"%=", b"*=", b"+=", b"^=", b"=>", b"<<=",
        b">>=", b"??=", b"==", b"!=", b"<>", b"===", b"!==", b"<=", b">=", b"&&", b"||", b".",
        b"??", b"?",
    ];
    let mut prev = s.prev_meaningful(i);
    if let Some(p) = prev {
        if s.is_punct(prev, b"@") {
            prev = s.prev_meaningful(p);
        } else if s.is_punct(prev, b")")
            && let Some(open) = s.match_backward(p).filter(|&open| s.is_cast_paren(open))
        {
            prev = s.prev_meaningful(open);
        }
    }
    s.is_any_punct(prev, OPERATORS)
        || s.is_any_keyword(prev, &[b"and", b"or", b"xor", b"return"])
        || prev.is_some_and(|p| is_yield(s, p))
        || prev.is_some_and(|p| s.is_punct(prev, b":") && !ends_label(s, p))
}

/// A "yield" or a "yield from", which is one token.
fn is_yield(s: &Stream, i: usize) -> bool {
    let v = &s.at(i).value;
    s.kind(i) == Kind::Keyword && v.len() >= 5 && v[..5].eq_ignore_ascii_case(b"yield")
}

/// The ":" at i is the one of "label:".
fn ends_label(s: &Stream, i: usize) -> bool {
    let Some(name) = s
        .prev_meaningful(i)
        .filter(|&name| s.kind(name) == Kind::Ident)
    else {
        return false;
    };
    let before = s.prev_meaningful(name);
    s.is_any_punct(before, &[b";", b"{", b"}"])
        || before.is_some_and(|p| s.kind(p) == Kind::OpenTag)
}

/// Line breaks between two tokens.
fn lines_between(s: &Stream, a: usize, b: usize) -> usize {
    s.tokens()[a + 1..b]
        .iter()
        .map(|t| line_breaks(&t.value))
        .sum()
}

/// Comments right before the call stay with it.
fn space_before(s: &mut Stream, i: usize, count: &LinesCount) -> bool {
    let mut start = s
        .prev_meaningful(i)
        .filter(|&p| s.is_punct(Some(p), b"@"))
        .unwrap_or(i);
    let Some(mut before) = s.prev_non_whitespace(start) else {
        return false;
    };
    let mut first = before;
    if s.at(before).is_comment()
        && let Some(code) = s.prev_meaningful(before)
    {
        if lines_between(s, code, before + 1) == 0 {
            first = code;
        } else if lines_between(s, before, i) == 1 {
            start = comment_start(s, before);
            let Some(prev) = s.prev_non_whitespace(start) else {
                return false;
            };
            (before, first) = (prev, prev);
        }
    }
    let lines = breaks(if s.is_punct(Some(first), b"{") {
        count.before_first
    } else {
        count.before
    });
    let eol = line_end(s);
    let mut value = eol.repeat(lines);
    if before + 1 == start {
        s.insert_at(start, Token::new(Kind::Whitespace, value));
        return true;
    }
    // other line breaks than those of the file do not count
    let space = s.at(before + 1).value.as_slice();
    let breaks: Vec<usize> = (eol.len()..=space.len())
        .filter(|&end| space[..end].ends_with(eol))
        .collect();
    if breaks.len() == lines {
        return false;
    }
    if line_breaks(space) > 0 {
        value.extend_from_slice(&space[breaks.last().copied().unwrap_or(0)..]);
    }
    s.set_value(before + 1, value);
    true
}

/// The first of the comments on the lines up to the one at i.
fn comment_start(s: &Stream, i: usize) -> usize {
    let mut start = i;
    if s.kind(i) == Kind::DocComment {
        return start;
    }
    while let Some(prev) = (0..start).rev().find(|&j| s.kind(j) == Kind::Comment)
        && lines_between(s, prev, start) == 1
    {
        start = prev;
    }
    start
}

fn space_after(s: &mut Stream, i: usize, count: &LinesCount) -> bool {
    let Some(mut end) = statement_end(s, i) else {
        return false;
    };
    let Some(mut after) = s.next_non_whitespace(end) else {
        return false;
    };
    let is_end =
        |i: Option<usize>| s.is_punct(i, b"}") || s.is_any_keyword(i, &[b"case", b"default"]);
    if s.at(after).is_comment() {
        let next = s.next_non_whitespace(after);
        let lines = lines_between(s, end, after);
        if lines == 0 || lines == 1 && is_end(next) {
            let Some(next) = next else {
                return false;
            };
            (end, after) = (after, next);
        }
    }
    let lines = breaks(if is_end(Some(after)) {
        count.after_last
    } else {
        count.after
    });
    set_lines(s, end, after, lines)
}

fn statement_end(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i + 1;
    while j < s.len() {
        if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            j = s.match_forward(j)?;
        } else if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            return None;
        } else if s.is_punct(Some(j), b";") {
            let next = s
                .next_meaningful(j)
                .filter(|&next| s.is_punct(Some(next), b";"));
            return Some(next.unwrap_or(j));
        }
        j += 1;
    }
    None
}

/// Leaves that many line breaks between two tokens with nothing but space between.
fn set_lines(s: &mut Stream, before: usize, after: usize, lines: usize) -> bool {
    let has_space = before + 1 < after;
    let space = if has_space {
        s.at(before + 1).value.as_slice()
    } else {
        b""
    };
    if line_breaks(space) == lines {
        return false;
    }
    let value = [&line_end(s).repeat(lines), after_last_break(space)].concat();
    if has_space {
        s.set_value(before + 1, value);
    } else {
        s.insert_at(after, Token::new(Kind::Whitespace, value));
    }
    true
}
