//! Array literals and lists of items that get a line each, like Symplify's
//! TokensNewliner.

use crate::stream::Stream;
use crate::token::{Kind, Token};

/// The "[" at i opens an array, not an offset or a destructuring target.
pub fn is_array_literal(s: &Stream, i: usize) -> bool {
    opens_array(s, i) && !is_destructuring(s, i)
}

pub fn opens_array(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"[") {
        return false;
    }
    let Some(p) = s.prev_meaningful(i) else {
        return true;
    };
    if s.is_punct(Some(p), b")") {
        // "(object) [...]" casts an array
        return s
            .match_backward(p)
            .is_some_and(|open| s.is_cast_paren(open));
    }
    let is_value = matches!(
        s.kind(p),
        Kind::Variable | Kind::Ident | Kind::String | Kind::Number
    );
    !is_value && !s.is_any_punct(Some(p), &[b"]", b"}"])
}

pub fn is_destructuring(s: &Stream, i: usize) -> bool {
    let after = s
        .match_forward(i)
        .and_then(|close| s.next_non_whitespace(close));
    if s.is_punct(after, b"=") {
        return true;
    }
    // after the "as" of a foreach
    let mut seen_as = false;
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            depth += 1;
        } else if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            if depth == 0 {
                return seen_as
                    && s.is_punct(Some(j), b"(")
                    && s.is_keyword(s.prev_meaningful(j), b"foreach");
            }
            depth -= 1;
        } else if depth == 0 {
            if s.is_any_punct(Some(j), &[b",", b";"]) {
                return false;
            }
            seen_as |= s.is_keyword(Some(j), b"as");
        }
    }
    false
}

/// The tokens between the brackets that are not in brackets of their own.
pub fn top_level(s: &Stream, open: usize, close: usize) -> impl Iterator<Item = usize> {
    let mut depth = 0;
    (open + 1..close).filter(move |&i| {
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            depth += 1;
            return depth == 1;
        }
        if s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
            depth -= 1;
            return false;
        }
        depth == 0
    })
}

pub fn has_key(s: &Stream, open: usize, close: usize) -> bool {
    top_level(s, open, close).any(|i| s.is_punct(Some(i), b"=>"))
}

fn has_line_break(s: &Stream, i: usize) -> bool {
    i < s.len() && s.kind(i) == Kind::Whitespace && s.at(i).has_newline()
}

/// Makes the space after the token at i v.
pub fn set_space_after(s: &mut Stream, i: usize, v: &[u8]) -> bool {
    if i + 1 >= s.len() || s.kind(i + 1) != Kind::Whitespace {
        s.insert_at(i + 1, Token::new(Kind::Whitespace, v));
        return true;
    }
    let differs = s.at(i + 1).value != v;
    if differs {
        s.set_value(i + 1, v);
    }
    differs
}

pub fn set_space_before(s: &mut Stream, i: usize, v: &[u8]) -> bool {
    set_space_after(
        s,
        if i > 0 && s.kind(i - 1) == Kind::Whitespace {
            i - 2
        } else {
            i - 1
        },
        v,
    )
}

/// The brackets get a line of their own, when they share it with an item.
pub fn break_brackets(s: &mut Stream, open: usize, close: usize) -> bool {
    let mut changed = false;
    if !has_line_break(s, close - 1) {
        changed |= set_space_before(s, close, b"\n");
    }
    if !has_line_break(s, open + 1) {
        changed |= set_space_after(s, open, b"\n");
    }
    changed
}

/// Each item gets a line of its own.
pub fn break_items(s: &mut Stream, open: usize, close: usize) -> bool {
    break_list(s, open, close, true)
}

/// Like break_items, without blank lines between the items and with one space
/// between a comma and the comment after it.
pub fn break_arguments(s: &mut Stream, open: usize, close: usize) -> bool {
    break_list(s, open, close, false)
}

fn break_list(s: &mut Stream, open: usize, close: usize, keeps_space: bool) -> bool {
    let base = line_indent(s, open);
    let item = [b"\n", base.as_slice(), s.indent().as_bytes()].concat();
    let commas: Vec<usize> = separators(s, open, close);
    let mut changed = set_space_before(s, close, &[b"\n", base.as_slice()].concat());
    for comma in commas.into_iter().rev() {
        changed |= break_after_comma(s, comma, &item, keeps_space);
    }
    changed |= break_after_comments(s, open, close, &item);
    changed | break_after_open(s, open, &item)
}

/// What the line the token at i is on starts with.
pub fn line_indent(s: &Stream, i: usize) -> Vec<u8> {
    (0..i)
        .rev()
        .filter(|&j| s.kind(j) == Kind::Whitespace)
        .find_map(|j| {
            let v = &s.at(j).value;
            let br = v.iter().rposition(|&c| c == b'\n')?;
            Some(v[br + 1..].to_vec())
        })
        .unwrap_or_default()
}

/// The commas between the items, without a trailing one.
fn separators(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut attribute_end = 0;
    top_level(s, open, close)
        .filter(|&i| {
            if s.kind(i) == Kind::AttributeStart {
                attribute_end = s.attribute_end(i).unwrap_or(i);
            }
            i > attribute_end && s.is_punct(Some(i), b",") && s.next_meaningful(i) != Some(close)
        })
        .collect()
}

fn break_after_comma(s: &mut Stream, comma: usize, item: &[u8], keeps_space: bool) -> bool {
    let mut next = comma + 1 + usize::from(s.is_inline_space(comma + 1));
    if next < s.len() && s.at(next).is_comment() {
        // a comment on the line of the comma stays there
        let mut changed = false;
        if !keeps_space && !ends_line(s, next) {
            changed = set_space_after(s, comma, b" ");
            next = comma + 2;
        }
        return changed | set_space_after(s, next, item);
    }
    let breaks = match s.tokens().get(comma + 1) {
        Some(t) if t.kind == Kind::Whitespace => t.value.iter().filter(|&&c| c == b'\n').count(),
        _ => 0,
    };
    let keeps_blank_lines = keeps_space
        || s.next_non_whitespace(comma)
            .is_some_and(|next| s.at(next).is_comment());
    let blank = match keeps_blank_lines {
        true => b"\n".repeat(breaks.saturating_sub(1)),
        false => Vec::new(),
    };
    set_space_after(s, comma, &[blank.as_slice(), item].concat())
}

/// The token at i is a comment with a line break right after it.
pub fn ends_line(s: &Stream, i: usize) -> bool {
    i + 1 < s.len()
        && s.at(i).is_comment()
        && s.kind(i + 1) == Kind::Whitespace
        && matches!(s.at(i + 1).value.first(), Some(b'\n' | b'\r'))
}

/// What follows a comment that starts a line goes to the next one.
fn break_after_comments(s: &mut Stream, open: usize, close: usize, item: &[u8]) -> bool {
    let comments: Vec<usize> = top_level(s, open, close)
        .filter(|&i| s.at(i).is_comment() && !s.at(i).is_line_comment())
        .filter(|&i| has_line_break(s, i - 1) && !has_line_break(s, i + 1))
        .filter(|&i| {
            let next = i + 1 + usize::from(s.is_inline_space(i + 1));
            next < close
                && !s.at(next).is_comment()
                && !s.is_any_punct(Some(next), &[b",", b")", b"]", b"}"])
        })
        .collect();
    let changed = !comments.is_empty();
    for i in comments.into_iter().rev() {
        set_space_after(s, i, item);
    }
    changed
}

fn break_after_open(s: &mut Stream, open: usize, item: &[u8]) -> bool {
    let is_comment = |i: usize| i < s.len() && s.at(i).is_comment();
    if is_comment(open + 1) {
        return false;
    }
    if is_comment(open + 2) {
        let next = s.next_meaningful(open + 2);
        let Some(next) = next.filter(|&next| !has_line_break(s, next - 1)) else {
            return false;
        };
        return set_space_before(s, next, item);
    }
    !s.is_punct(s.next_meaningful(open), b")") && set_space_after(s, open, item)
}

/// The "(" of "function __construct(" when the token at i is its name.
pub fn constructor_parameters(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let is_name = s.kind(i) == Kind::Ident && s.at(i).value.eq_ignore_ascii_case(b"__construct");
    if !is_name || !s.is_keyword(s.prev_meaningful(i), b"function") {
        return None;
    }
    parameters(s, i)
}

/// The parentheses after the name at i, when there is something between them.
pub fn parameters(s: &Stream, name: usize) -> Option<(usize, usize)> {
    let open = s
        .next_meaningful(name)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let close = s.match_forward(open)?;
    (s.next_meaningful(open) != Some(close)).then_some((open, close))
}

pub fn has_promoted(s: &Stream, open: usize, close: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[b"public", b"protected", b"private", b"readonly"];
    top_level(s, open, close).any(|i| s.is_any_keyword(Some(i), MODIFIERS))
}
