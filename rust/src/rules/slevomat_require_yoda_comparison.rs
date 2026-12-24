use super::no_whitespace_before_comma_in_array::is_dynamic_brace;
use super::trailing_array_comma::opens_short_array;
use crate::calls::{is_constant_string, relex};
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::phpcs::{cast_close, expand_tabs, spaces_to_tabs};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;
use crate::words::would_glue;

/// "$a === 1" -> "1 === $a", for anything that is more constant than the left side.
pub struct RequireYodaComparison;

impl Fixer for RequireYodaComparison {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireYodaComparisonSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let variable_on_right = sniff_properties::bool(options, "alwaysVariableOnRight", false);
        with_options(RequireYodaComparison, variable_on_right, |&v, s| {
            fix_with(v, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

/// With variable_on_right a variable also goes behind a call.
fn fix_with(variable_on_right: bool, s: &mut Stream) -> bool {
    swap_comparisons(s, |s, left, right| {
        matches!((dynamism(s, left), dynamism(s, right)), (Some(l), Some(r))
            if l > r && (variable_on_right || l < CALL || r < CALL))
    })
}

/// First and last token.
pub(super) type Side = (usize, usize);

const COMPARISONS: &[&[u8]] = &[b"===", b"!==", b"==", b"!=", b"<>"];

/// Names that Slevomat gives no place in the order.
const NO_CONSTANTS: &[&[u8]] = &[
    b"self",
    b"parent",
    b"__line__",
    b"__file__",
    b"__dir__",
    b"__function__",
    b"__class__",
    b"__trait__",
    b"__method__",
    b"__property__",
    b"__namespace__",
];

/// How much a side can change. From CALL on, the order of two does not matter.
pub(super) const CALL: u16 = 998;

/// Swaps the sides of each comparison that is_wrong accepts.
pub(super) fn swap_comparisons(
    s: &mut Stream,
    is_wrong: impl Fn(&Stream, Side, Side) -> bool,
) -> bool {
    let mut changed = false;
    // a comparison within another waits for the next round
    for _ in 0..50 {
        let found: Vec<(Side, Side)> = code_tokens(s)
            .into_iter()
            .filter(|&i| s.is_any_punct(Some(i), COMPARISONS))
            .filter_map(|i| Some((left_side(s, i)?, right_side(s, i)?)))
            .filter(|&(left, right)| is_wrong(s, left, right))
            .filter(|&(left, right)| !glues(s, left, right))
            .collect();
        let mut end = usize::MAX;
        for &(left, right) in found.iter().rev() {
            if right.1 < end {
                let middle = s.tokens()[left.1 + 1..right.0].to_vec();
                let swapped = [vec![side_text(s, right)], middle, vec![side_text(s, left)]];
                s.replace_range(left.0, right.1, swapped.concat());
                end = left.0;
            }
        }
        if found.is_empty() {
            break;
        }
        relex(s);
        changed = true;
    }
    changed
}

/// A side as one token. PHP_CodeSniffer indents its lines with tabs.
fn side_text(s: &Stream, (start, end): Side) -> Token {
    let mut out = Vec::new();
    for t in &s.tokens()[start..=end] {
        if !t.is_trivia() {
            out.extend_from_slice(&t.value);
            continue;
        }
        for (n, line) in t.value.split_inclusive(|&c| c == b'\n').enumerate() {
            match n {
                0 => out.extend_from_slice(line),
                _ => out.extend(spaces_to_tabs(&expand_tabs(line, 0).0)),
            }
        }
    }
    Token::new(Kind::Unknown, out)
}

fn glues(s: &Stream, left: Side, right: Side) -> bool {
    let value = |i: usize| s.tokens().get(i).map_or(&b""[..], |t| &t.value);
    would_glue(value(left.0 - 1), value(right.0)) || would_glue(value(left.1), value(right.1 + 1))
}

/// What binds weaker than a comparison, or is no part of an expression.
fn ends_side(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    let is_yield = t.value.len() >= 5 && t.value[..5].eq_ignore_ascii_case(b"yield");
    matches!(t.kind, Kind::OpenTag | Kind::CloseTag | Kind::InlineHtml)
        || is_assignment(t)
        || s.is_any_punct(
            Some(i),
            &[
                b"&&", b"||", b";", b"?", b":", b",", b"??", b"=>", b"&", b"|", b"^",
            ],
        )
        || t.kind == Kind::Keyword
            && (is_yield
                || s.is_any_keyword(
                    Some(i),
                    &[
                        b"and",
                        b"or",
                        b"xor",
                        b"case",
                        b"return",
                        b"echo",
                        b"print",
                        b"throw",
                        b"else",
                        b"do",
                        b"include",
                        b"include_once",
                        b"require",
                        b"require_once",
                    ],
                ))
}

fn left_side(s: &Stream, operator: usize) -> Option<Side> {
    let mut first = None;
    let mut i = operator;
    while i > 0 {
        i -= 1;
        if s.at(i).is_comment() {
            let before = s.prev_meaningful(i);
            let is_end = before.is_none_or(|b| {
                ends_side(s, b) || s.is_any_punct(before, &[b"(", b"[", b"{", b"}"])
            });
            return first.filter(|_| is_end).zip(last_of(s, operator));
        }
        if s.is_punct(Some(i), b"{") {
            // Slevomat takes the brace for a part of the side
            return None;
        }
        if ends_side(s, i) || s.is_any_punct(Some(i), &[b"(", b"["]) {
            break;
        }
        if s.is_any_punct(Some(i), &[b")", b"]"]) {
            i = s.match_backward(i)?;
        } else if s.is_punct(Some(i), b"}") {
            let open = s.match_backward(i)?;
            if !is_dynamic_brace(s, open) && s.kind(open - 1) != Kind::Variable {
                return None;
            }
            i = open;
        }
        if s.kind(i) != Kind::Whitespace {
            first = Some(i);
        }
    }
    first.zip(last_of(s, operator))
}

fn last_of(s: &Stream, operator: usize) -> Option<usize> {
    s.prev_non_whitespace(operator)
}

fn right_side(s: &Stream, operator: usize) -> Option<Side> {
    let first = s.next_non_whitespace(operator)?;
    let mut last = None;
    let mut i = first;
    while i < s.len() {
        if s.at(i).is_comment() {
            let next = s.next_meaningful(i);
            let is_end =
                next.is_none_or(|n| ends_side(s, n) || s.is_any_punct(next, &[b")", b"]", b"}"]));
            last = last.filter(|_| is_end);
            break;
        }
        if ends_side(s, i) || s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
            break;
        }
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i)?;
        }
        if s.kind(i) != Kind::Whitespace {
            last = Some(i);
        }
        i += 1;
    }
    last.map(|last| (first, last))
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Variable,
    /// A word without a namespace
    Word,
    /// A literal or an array
    Value,
    DoubleColon,
    Other,
}

/// YodaHelper::getDynamismForTokens
pub(super) fn dynamism(s: &Stream, (start, end): Side) -> Option<u16> {
    let mut parts = Vec::new();
    let mut i = start;
    while i <= end {
        if s.at(i).is_trivia() || s.is_any_punct(Some(i), &[b"+", b"-"]) {
            i += 1;
        } else if let Some(close) = cast_close(s, i) {
            i = close + 1;
        } else {
            let (part, last) = part(s, i);
            parts.push(part);
            i = last + 1;
        }
    }
    let first = *parts.first()?;
    if first == Part::Variable {
        return Some(999);
    }
    if s.is_punct(Some(end), b")") {
        let open = s.match_backward(end)?;
        let is_array = s.is_keyword(s.prev_meaningful(open), b"array");
        return Some(if is_array { 0 } else { CALL });
    }
    match (parts.as_slice(), first) {
        ([Part::Word], _) | ([_, .., Part::DoubleColon, Part::Word], _) => Some(1),
        ([_, .., Part::DoubleColon, Part::Variable], _) => Some(999),
        (_, Part::Value) => Some(0),
        (_, Part::Word) => Some(CALL),
        _ => None,
    }
}

/// The part at i, with the last token of its name.
fn part(s: &Stream, i: usize) -> (Part, usize) {
    let t = s.at(i);
    let is_member = s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"]);
    let part = match t.kind {
        Kind::Variable if t.value != b"$" => Part::Variable,
        Kind::Number => Part::Value,
        Kind::String if is_constant_string(t) => Part::Value,
        Kind::Keyword if is_member => Part::Word,
        Kind::Keyword if s.is_keyword(Some(i), b"array") => Part::Value,
        Kind::Punct if t.value == b"::" => Part::DoubleColon,
        Kind::Punct if opens_short_array(s, i) => Part::Value,
        Kind::Ident => return name(s, i, is_member),
        Kind::Punct if t.value == b"\\" => return name(s, i, is_member),
        _ => Part::Other,
    };
    (part, i)
}

fn name(s: &Stream, i: usize, is_member: bool) -> (Part, usize) {
    let is_part = |j: usize| s.kind(j) == Kind::Ident || s.is_punct(Some(j), b"\\");
    let last = (i..s.len()).take_while(|&j| is_part(j)).last().unwrap_or(i);
    let word = if s.is_punct(Some(i), b"\\") { i + 1 } else { i };
    if word != last {
        return (Part::Other, last);
    }
    let value = s.at(word).value.to_ascii_lowercase();
    if !is_member && NO_CONSTANTS.contains(&value.as_slice()) {
        return (Part::Other, last);
    }
    let is_literal = matches!(value.as_slice(), b"true" | b"false" | b"null");
    let part = match (is_literal && !is_member, word == i) {
        (true, _) => Part::Value,
        (_, true) => Part::Word,
        _ => Part::Other,
    };
    (part, last)
}
