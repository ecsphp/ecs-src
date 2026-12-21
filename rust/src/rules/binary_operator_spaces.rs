use super::binary_operator_align::{Run, SUPPORTED, Strategy};
use super::no_whitespace_before_comma_in_array::is_construct;
use super::ternary_operator_spaces::is_type_colon;
use super::unary_operator_spaces::is_predecessor;
use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space around binary operators: "$a=$b+1" -> "$a = $b + 1".
#[derive(Clone, Default)]
pub struct BinaryOperatorSpaces {
    /// The strategy of each operator it changes; None is single_space for all.
    pub operators: Option<Vec<(String, Strategy)>>,
}

impl Fixer for BinaryOperatorSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\BinaryOperatorSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/BinaryOperatorSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        -32
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let default = match options.get("default") {
            Some(Value::Null) => None,
            Some(v) => Some(
                v.as_str()
                    .and_then(Strategy::parse)
                    .unwrap_or(Strategy::SingleSpace),
            ),
            None => Some(Strategy::SingleSpace),
        };
        let mut operators: Vec<(String, Strategy)> = match default {
            Some(strategy) => SUPPORTED
                .iter()
                .map(|op| (op.to_string(), strategy))
                .collect(),
            None => Vec::new(),
        };
        if let Some(Value::Object(overrides)) = options.get("operators") {
            for (op, v) in overrides {
                if !SUPPORTED.contains(&op.as_str()) {
                    continue;
                }
                if *v == Value::Null {
                    operators.retain(|(o, _)| o != op);
                } else if let Some(strategy) = v.as_str().and_then(Strategy::parse) {
                    match operators.iter_mut().find(|(o, _)| o == op) {
                        Some(entry) => entry.1 = strategy,
                        None => operators.push((op.clone(), strategy)),
                    }
                }
            }
        }
        Some(Box::new(BinaryOperatorSpaces {
            operators: Some(operators),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if let Some(operators) = &self.operators {
            return Run::new(operators).fix(s);
        }
        let mut changed = false;
        let mut next = s.len().saturating_sub(1);
        while next > 1 {
            let i = next - 1;
            next = i;
            if !is_binary_operator(s, i) {
                continue;
            }
            // the token before an operator is none
            next = i - 1;
            if s.is_punct(Some(i), b".") || is_declare_equal(s, i) {
                continue;
            }
            if s.kind(i + 1) != Kind::Whitespace {
                s.insert_at(i + 1, space());
                changed = true;
            } else {
                changed |= set_one_space(s, i + 1, s.next_non_whitespace(i));
            }
            if s.kind(i - 1) != Kind::Whitespace {
                s.insert_at(i, space());
                changed = true;
            } else {
                changed |= set_one_space(s, i - 1, s.prev_non_whitespace(i));
            }
        }
        changed
    }
}

/// Line breaks and the space next to a comment stay.
fn set_one_space(s: &mut Stream, i: usize, neighbor: Option<usize>) -> bool {
    let v = s.at(i).value.as_slice();
    if v == b" " || v.contains(&b'\n') || neighbor.is_some_and(|n| s.at(n).is_comment()) {
        return false;
    }
    s.set(i, space());
    true
}

/// The "=" of "declare(strict_types=1)", which DeclareEqualNormalize fixes.
fn is_declare_equal(s: &Stream, i: usize) -> bool {
    let open = s
        .prev_meaningful(i)
        .filter(|&name| s.is_punct(Some(i), b"=") && s.kind(name) == Kind::Ident)
        .and_then(|name| s.prev_meaningful(name))
        .filter(|&open| s.is_punct(Some(open), b"("));
    open.is_some_and(|open| s.is_keyword(s.prev_meaningful(open), b"declare"))
}

/// TokensAnalyzer::isBinaryOperator
pub(crate) fn is_binary_operator(s: &Stream, i: usize) -> bool {
    if s.kind(i) == Kind::Keyword {
        return s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
            && !s
                .next_meaningful(i)
                .is_some_and(|n| s.is_named_argument_colon(n));
    }
    if s.kind(i) != Kind::Punct {
        return false;
    }
    match s.at(i).value.as_slice() {
        b"+" | b"-" => !is_predecessor(s, i),
        b"&" => !is_type_operator(s, i) && !is_predecessor(s, i),
        b"|" => !is_type_operator(s, i),
        b"=" | b"*" | b"/" | b"%" | b"<" | b">" | b"^" | b"." | b"&=" | b"&&" | b"||" | b".="
        | b"/=" | b"=>" | b"==" | b">=" | b"===" | b"!=" | b"<>" | b"!==" | b"<=" | b"-="
        | b"%=" | b"*=" | b"|=" | b"+=" | b"**" | b"**=" | b"<<" | b"<<=" | b">>" | b">>="
        | b"^=" | b"<=>" | b"??" | b"??=" => true,
        _ => false,
    }
}

/// The "|" or "&" at i joins types (AbstractTypeTransformer::isPartOfType).
fn is_type_operator(s: &Stream, i: usize) -> bool {
    if s.is_punct(Some(i), b"&")
        && s.next_meaningful(i)
            .is_some_and(|n| s.kind(n) == Kind::Variable || s.is_punct(Some(n), b"..."))
    {
        return false;
    }
    let before = (0..i).rev().find(|&j| !is_type_token(s, j));
    if s.is_any_keyword(before, &[b"catch", b"const"])
        || before.is_some_and(|b| s.is_punct(Some(b), b":") && is_type_colon(s, b))
    {
        return true;
    }
    let Some(after) = (i + 1..s.len()).find(|&j| !is_type_token(s, j)) else {
        return false;
    };
    if s.is_punct(Some(after), b"...") {
        return true;
    }
    if s.kind(after) != Kind::Variable || s.at(after).value.len() < 2 {
        return false;
    }
    let Some(before_variable) = s.prev_meaningful(after) else {
        return false;
    };
    if !s.is_punct(Some(before_variable), b"&") {
        return ends_type(s, before_variable);
    }
    // a reference after a parameter type, or a bitwise and
    for j in (0..i).rev() {
        if s.is_any_keyword(Some(j), &[b"fn", b"function"]) {
            return true;
        }
        if s.kind(j) == Kind::CloseTag || s.is_any_punct(Some(j), &[b"{", b"}", b";"]) {
            return false;
        }
    }
    false
}

fn is_type_token(s: &Stream, i: usize) -> bool {
    s.at(i).is_trivia() || s.is_any_punct(Some(i), &[b"|", b"&", b"("]) || ends_type(s, i)
}

fn ends_type(s: &Stream, i: usize) -> bool {
    match s.kind(i) {
        Kind::Punct => s.is_any_punct(Some(i), &[b")", b"\\"]),
        Kind::Ident => !is_construct(s, i),
        Kind::Keyword if s.is_keyword(Some(i), b"array") => !s.is_punct(s.next_meaningful(i), b"("),
        Kind::Keyword => s.at(i).names_native_type(),
        _ => false,
    }
}
