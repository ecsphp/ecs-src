use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::joins_types;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

use super::{is_nullable_type, is_type_colon};

/// Moves an operator at the end of a line to the start of the next one, or
/// with the position "end" the other way.
#[derive(Clone, Copy, Default)]
pub struct OperatorLinebreak {
    /// Only "&&", "||", "and", "or" and "xor" move
    pub only_booleans: bool,
    pub at_end: bool,
}

impl Fixer for OperatorLinebreak {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/OperatorLinebreakFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("only_booleans").and_then(Value::as_bool) {
            f.only_booleans = v;
        }
        if let Some(position) = options.get("position").and_then(Value::as_str) {
            f.at_end = position == "end";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let case_colons = case_colons(s);
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            let is_boolean = s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
                || s.is_any_punct(Some(i), &[b"||", b"&&"]);
            if (self.only_booleans && !is_boolean) || !is_operator(s, i) || case_colons.contains(&i)
            {
                continue;
            }
            let previous = s.prev_meaningful(i);
            // "?:" moves as one
            let first = match previous {
                Some(p) if s.is_punct(Some(i), b":") && s.is_punct(previous, b"?") => p,
                _ => i,
            };
            let Some(next) = s.next_meaningful(i) else {
                continue;
            };
            let ends_line = s.tokens()[i..next].iter().any(Token::has_newline);
            let Some(before) = s.prev_meaningful(first) else {
                continue;
            };
            if self.at_end {
                if s.tokens()[before + 1..first].iter().any(Token::has_newline) {
                    move_after(s, first, i, before);
                    changed = true;
                    i = first;
                }
            } else if ends_line {
                move_before(s, first, i, next);
                changed = true;
                i = first;
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

const OPERATORS: &[&[u8]] = &[
    b"||", b"&&", b".", b"+", b"-", b"*", b"/", b"%", b"**", b"==", b"===", b"!=", b"!==", b"<>",
    b"<", b">", b"<=", b">=", b"<=>", b"??", b"=>", b"=", b".=", b"+=", b"-=", b"*=", b"/=", b"%=",
    b"**=", b"&=", b"|=", b"^=", b"<<=", b">>=", b"??=", b"^", b"<<", b">>", b"|", b"&", b":",
    b"?", b"->", b"?->", b"::", b"|>",
];

fn is_operator(s: &Stream, i: usize) -> bool {
    let at = Some(i);
    if s.is_any_keyword(at, &[b"and", b"or", b"xor"]) {
        return true;
    }
    if !s.is_any_punct(at, OPERATORS) {
        return false;
    }
    match s.at(i).value.as_slice() {
        b":" => {
            !is_type_colon(s, i)
                && !s.is_named_argument_colon(i)
                && !ends_label(s, i)
                && !opens_alternative_block(s, i)
        }
        b"?" => !is_nullable_type(s, i),
        b"|" => !joins_types(s, at),
        b"&" => !joins_types(s, at) && !is_reference(s, i),
        _ => true,
    }
}

fn is_reference(s: &Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    let before_variable =
        s.is_punct(next, b"...") || next.is_some_and(|n| s.kind(n) == Kind::Variable);
    if before_variable && s.enclosing_parameter_list(i).is_some() {
        return true;
    }
    let Some(previous) = s.prev_meaningful(i) else {
        return false;
    };
    if s.is_any_punct(Some(previous), &[b"=", b"=>"])
        || s.is_any_keyword(
            Some(previous),
            &[b"as", b"callable", b"array", b"function", b"fn"],
        )
    {
        return true;
    }
    let before = if s.kind(previous) == Kind::Ident {
        s.prev_meaningful(previous)
    } else {
        Some(previous)
    };
    s.is_any_punct(before, &[b"(", b",", b"\\"])
        || before.is_some_and(|p| s.is_punct(before, b"?") && is_nullable_type(s, p))
}

/// "label:"
fn ends_label(s: &Stream, i: usize) -> bool {
    let name = s.prev_meaningful(i).filter(|&p| s.kind(p) == Kind::Ident);
    let before = name.and_then(|name| s.prev_meaningful(name));
    s.is_any_punct(before, &[b":", b";", b"{", b"}"])
        || before.is_some_and(|p| s.kind(p) == Kind::OpenTag)
}

/// "if (...):" or "else:"
pub(super) fn opens_alternative_block(s: &Stream, i: usize) -> bool {
    let previous = s.prev_meaningful(i);
    if s.is_keyword(previous, b"else") {
        return true;
    }
    let before = previous
        .filter(|_| s.is_punct(previous, b")"))
        .and_then(|close| s.match_backward(close))
        .and_then(|open| s.prev_meaningful(open));
    s.is_any_keyword(
        before,
        &[
            b"declare", b"elseif", b"for", b"foreach", b"if", b"switch", b"while",
        ],
    )
}

/// A switch, match or enum around the current token.
struct Structure {
    is_switch: bool,
    /// "switch (...):"
    is_alternative: bool,
    depth: i32,
}

/// The ":" after "case ..." and "default" of switches.
pub(super) fn case_colons(s: &Stream) -> Vec<usize> {
    let mut colons = Vec::new();
    let mut structures: Vec<Structure> = Vec::new();
    for i in 0..s.len() {
        let at = Some(i);
        let next = s.next_meaningful(i);
        let is_enum = s.is_keyword(at, b"enum") && next.is_some_and(|n| s.kind(n) == Kind::Ident);
        if is_enum || s.is_any_keyword(at, &[b"switch", b"match"]) {
            let is_switch = s.is_keyword(at, b"switch");
            let body = next
                .filter(|&open| is_switch && s.is_punct(Some(open), b"("))
                .and_then(|open| s.match_forward(open))
                .and_then(|close| s.next_meaningful(close));
            structures.push(Structure {
                is_switch,
                is_alternative: s.is_punct(body, b":"),
                depth: 0,
            });
            continue;
        }
        let Some(structure) = structures.last_mut() else {
            continue;
        };
        if s.is_punct(at, b"{") {
            structure.depth += 1;
        } else if s.is_punct(at, b"}") {
            structure.depth -= 1;
            if structure.depth == 0 && !structure.is_alternative {
                structures.pop();
            }
        } else if s.is_keyword(at, b"endswitch") {
            structures.pop();
        } else if structure.is_switch && s.is_keyword(at, b"case") {
            colons.extend(colon_of_case(s, i));
        } else if structure.is_switch && s.is_keyword(at, b"default") {
            colons.extend(s.next_punct(i, &[b":", b";"]));
        }
    }
    colons
}

fn colon_of_case(s: &Stream, case: usize) -> Option<usize> {
    let mut ternaries = 0;
    let mut i = case + 1;
    while i < s.len() {
        let at = Some(i);
        if s.is_any_punct(at, &[b"(", b"{", b"["]) {
            i = s.match_forward(i)?;
        } else if s.is_punct(at, b"?") {
            ternaries += 1;
        } else if s.is_punct(at, b";") {
            return None;
        } else if s.is_punct(at, b":") {
            if ternaries == 0 {
                return at;
            }
            ternaries -= 1;
        }
        i += 1;
    }
    None
}

/// Moves the operator in first..=last before the token at next.
fn move_before(s: &mut Stream, first: usize, last: usize, next: usize) {
    let mut operator = vec![s.at(first).clone()];
    if last > first {
        operator.push(s.at(last).clone());
    }
    let had_space = s.kind(first - 1) == Kind::Whitespace;
    for i in [first, last] {
        // the empty token keeps its kind, so an operator before it stays
        s.set_value(i, b"");
        if s.kind(i - 1) == Kind::Whitespace {
            s.clear(i - 1);
        }
    }
    if had_space || would_merge(&operator, &s.at(next).value) {
        operator.push(Token::new(Kind::Whitespace, b" "));
    }
    s.insert_slice_at(next, operator);
}

/// Moves the operator in first..=last after the token at before.
fn move_after(s: &mut Stream, first: usize, last: usize, before: usize) {
    let mut operator = Vec::new();
    if last + 1 < s.len() && s.kind(last + 1) == Kind::Whitespace {
        operator.push(Token::new(Kind::Whitespace, b" "));
    }
    operator.push(s.at(first).clone());
    if last > first {
        operator.push(s.at(last).clone());
    }
    for i in [first, last] {
        s.set_value(i, b"");
        if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
            s.clear(i + 1);
        }
    }
    s.insert_slice_at(before + 1, operator);
}

/// Without a space, "-" and "-$a" would become "--$a", and "." and "5" ".5".
fn would_merge(operator: &[Token], next: &[u8]) -> bool {
    let last = operator.last().and_then(|t| t.value.last());
    let (Some(last), Some(first)) = (last, next.first()) else {
        return false;
    };
    let is_word = |c: &u8| *c == b'_' || *c >= 0x80 || c.is_ascii_alphanumeric();
    (last == first && !matches!(last, b'(' | b')'))
        || (*last == b'.' && first.is_ascii_digit())
        || (is_word(last) && is_word(first))
}
