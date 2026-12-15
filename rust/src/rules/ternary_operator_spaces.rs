use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use std::collections::HashSet;

use crate::token::{Kind, Token};

/// Puts a single space around the "?" and ":" of a ternary: "$a?$b:$c" -> "$a ? $b : $c".
pub struct TernaryOperatorSpaces;

impl Fixer for TernaryOperatorSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\TernaryOperatorSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/TernaryOperatorSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut switch_colons = None;
        let mut operators = Vec::new();
        for i in 0..s.len() {
            let is_operator = if s.is_punct(Some(i), b"?") {
                !is_nullable_type(s, i)
            } else {
                s.is_punct(Some(i), b":")
                    && !is_type_colon(s, i)
                    && !is_named_argument_colon(s, i)
                    && !ends_goto_label(s, i)
                    && !opens_alternative_syntax(s, i)
                    && !switch_colons
                        .get_or_insert_with(|| find_switch_colons(s))
                        .contains(&i)
            };
            if is_operator {
                operators.push(i);
            }
        }
        // from the end, so the indexes stay valid
        for i in operators.into_iter().rev() {
            if s.is_punct(Some(i), b"?") && s.is_punct(s.next_non_whitespace(i), b":") {
                if s.kind(i + 1) == Kind::Whitespace {
                    s.remove_at(i + 1);
                    changed = true;
                }
            } else {
                changed |= ensure_space(s, i + 1, i + 1);
            }
            let is_elvis_end =
                s.is_punct(Some(i), b":") && s.is_punct(s.prev_non_whitespace(i), b"?");
            if i > 0 && !is_elvis_end {
                changed |= ensure_space(s, i - 1, i);
            }
        }
        changed
    }
}

/// Makes the whitespace at i a single space, or inserts one at insert_at. A line
/// break and the space after a comment stay.
fn ensure_space(s: &mut Stream, i: usize, insert_at: usize) -> bool {
    if i >= s.len() {
        return false;
    }
    if s.kind(i) != Kind::Whitespace {
        s.insert_at(insert_at, Token::new(Kind::Whitespace, b" "));
        return true;
    }
    if s.at(i).has_newline() || s.at(i).value == b" " || (i > 0 && s.at(i - 1).is_comment()) {
        return false;
    }
    s.set_value(i, b" ");
    true
}

/// NullableTypeTransformer
fn is_nullable_type(s: &Stream, i: usize) -> bool {
    let Some(p) = s.prev_meaningful(i) else {
        return false;
    };
    if s.is_keyword(Some(p), b"static") {
        return !s.is_keyword(s.prev_meaningful(p), b"instanceof");
    }
    s.is_punct(Some(p), b"(")
        || s.is_punct(Some(p), b",")
        || s.kind(p) == Kind::AttributeEnd
        || (s.is_punct(Some(p), b":") && is_type_colon(s, p))
        || s.is_property_modifier(p)
        || [&b"const"[..], b"abstract", b"final"]
            .iter()
            .any(|word| s.is_keyword(Some(p), word))
}

/// TypeColonTransformer: the ":" before a return type or an enum's backing type.
fn is_type_colon(s: &Stream, i: usize) -> bool {
    let Some(end) = s.prev_meaningful(i) else {
        return false;
    };
    if s.is_keyword(s.prev_meaningful(end), b"enum") {
        return true;
    }
    if !s.is_punct(Some(end), b")") {
        return false;
    }
    let Some(mut p) = s
        .match_backward(end)
        .and_then(|open| s.prev_meaningful(open))
    else {
        return false;
    };
    let is_return_ref = |p: usize| {
        let before = s.prev_meaningful(p);
        s.is_punct(Some(p), b"&")
            && (s.is_keyword(before, b"function") || s.is_keyword(before, b"fn"))
    };
    let before = s.prev_meaningful(p);
    // a reserved word can name a function: "function list()"
    let is_name = s.kind(p) == Kind::Ident
        || (s.kind(p) == Kind::Keyword
            && (s.is_keyword(before, b"function") || before.is_some_and(is_return_ref)));
    if is_name {
        let Some(before) = before else {
            return false;
        };
        p = before;
    }
    [&b"function"[..], b"fn", b"use"]
        .iter()
        .any(|word| s.is_keyword(Some(p), word))
        || is_return_ref(p)
}

fn is_named_argument_colon(s: &Stream, i: usize) -> bool {
    let name = s
        .prev_meaningful(i)
        .filter(|&p| matches!(s.kind(p), Kind::Ident | Kind::Keyword));
    let before = name.and_then(|n| s.prev_meaningful(n));
    s.is_punct(before, b",") || s.is_punct(before, b"(")
}

fn ends_goto_label(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i)
        .filter(|&p| s.kind(p) == Kind::Ident)
        .and_then(|p| s.prev_meaningful(p))
        .map(|p| s.at(p))
        .is_some_and(|t| {
            t.kind == Kind::OpenTag
                || (t.kind == Kind::Punct
                    && matches!(t.value.as_slice(), b":" | b";" | b"{" | b"}"))
        })
}

fn opens_alternative_syntax(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    if s.is_keyword(prev, b"else") {
        return true;
    }
    let control = prev
        .filter(|&p| s.is_punct(Some(p), b")"))
        .and_then(|close| s.match_backward(close))
        .and_then(|open| s.prev_meaningful(open));
    [
        &b"declare"[..],
        b"elseif",
        b"for",
        b"foreach",
        b"if",
        b"switch",
        b"while",
    ]
    .iter()
    .any(|word| s.is_keyword(control, word))
}

/// A switch, match or enum being walked.
struct Level {
    is_switch: bool,
    braces: i32,
    is_alternative: bool,
}

/// ControlCaseStructuresAnalyzer: every ":" that opens a switch body or ends a
/// case label.
fn find_switch_colons(s: &Stream) -> HashSet<usize> {
    let mut colons = HashSet::new();
    let mut stack: Vec<Level> = Vec::new();
    for i in 0..s.len() {
        let is_switch = s.is_keyword(Some(i), b"switch");
        let is_enum = || {
            s.is_keyword(Some(i), b"enum")
                && s.next_meaningful(i)
                    .is_some_and(|n| s.kind(n) == Kind::Ident)
        };
        if is_switch || s.is_keyword(Some(i), b"match") || is_enum() {
            let body = s
                .next_meaningful(i)
                .filter(|&open| is_switch && s.is_punct(Some(open), b"("))
                .and_then(|open| s.match_forward(open))
                .and_then(|close| s.next_meaningful(close))
                .filter(|&body| s.is_punct(Some(body), b":"));
            colons.extend(body);
            stack.push(Level {
                is_switch,
                braces: 0,
                is_alternative: body.is_some(),
            });
            continue;
        }
        let Some(top) = stack.last_mut() else {
            continue;
        };
        if s.is_punct(Some(i), b"{") {
            top.braces += 1;
        } else if s.is_punct(Some(i), b"}") {
            top.braces -= 1;
            if top.braces == 0 && !top.is_alternative {
                stack.pop();
            }
        } else if s.is_keyword(Some(i), b"endswitch") {
            stack.pop();
        } else if top.is_switch && s.is_keyword(Some(i), b"case") {
            colons.extend(case_colon(s, i));
        } else if top.is_switch && s.is_keyword(Some(i), b"default") {
            let end =
                (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b":") || s.is_punct(Some(j), b";"));
            colons.extend(end.filter(|&j| s.is_punct(Some(j), b":")));
        }
    }
    colons
}

/// The ":" that ends the case label at i, past blocks and ternaries.
fn case_colon(s: &Stream, i: usize) -> Option<usize> {
    let mut ternaries = 0;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b"(" | b"{" => j = s.match_forward(j).unwrap_or(j),
            b"?" => ternaries += 1,
            b":" | b";" if ternaries > 0 => ternaries -= 1,
            b":" => return Some(j),
            b";" => return None,
            _ => {}
        }
    }
    None
}
