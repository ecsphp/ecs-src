use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::{code_tokens, string_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Combines an assignment with its operator: "$a = $a + 1" -> "$a += 1".
pub struct RequireCombinedAssignmentOperator;

impl Fixer for RequireCombinedAssignmentOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Operators\RequireCombinedAssignmentOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Operators/RequireCombinedAssignmentOperatorSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let assignments: Vec<(usize, usize)> = code_tokens(s)
            .into_iter()
            .filter(|&i| s.is_punct(Some(i), b"="))
            .filter_map(|i| Some((i, combinable(s, i)?)))
            .collect();
        for &(equals, operator) in assignments.iter().rev() {
            let combined = [&s.at(operator).value[..], b"="].concat();
            s.set_value(equals, combined);
            for i in equals + 1..=operator {
                s.set_value(i, b"");
            }
        }
        if !assignments.is_empty() {
            relex(s);
        }
        !assignments.is_empty()
    }
}

const COMBINED: &[&[u8]] = &[
    b"&", b"|", b".", b"/", b"-", b"**", b"%", b"*", b"+", b"<<", b">>", b"^",
];

/// The sniff leaves assignments with another one of these alone.
const OPERATORS: &[&[u8]] = &[
    b"+", b"-", b"*", b"/", b"%", b"**", b"<=>", b"??", b"&", b"|", b"^", b"<<", b">>",
];

/// The operator that the "=" at i can be combined with.
fn combinable(s: &Stream, i: usize) -> Option<usize> {
    let start = s.next_meaningful(i)?;
    let end = operand_end(s, start)?;
    let operator = s
        .next_meaningful(end)
        .filter(|&op| s.is_any_punct(Some(op), COMBINED))?;
    let is_number = |n: usize| s.kind(n) == Kind::Number;
    if s.is_punct(Some(end), b"]") && !s.next_meaningful(operator).is_some_and(is_number) {
        return None;
    }
    let is_safe = is_assigned(s, i, start, end)
        && !s.has_comment(i, operator)
        && !has_other_operator(s, operator)
        && !binds_looser(s, operator);
    is_safe.then_some(operator)
}

/// The end of a variable, property or static property without a call.
fn operand_end(s: &Stream, start: usize) -> Option<usize> {
    let mut end = start;
    while s.at(end).is(Kind::Variable, b"$") {
        end = s.next_meaningful(end)?;
    }
    if s.kind(end) != Kind::Variable {
        let is_part = |n: usize| s.kind(n) == Kind::Ident || s.is_punct(Some(n), b"\\");
        if !is_part(end) && !s.is_keyword(Some(end), b"static") {
            return None;
        }
        while is_part(end + 1) {
            end += 1;
        }
        s.next_meaningful(end)
            .filter(|&n| s.is_punct(Some(n), b"::"))?;
    }
    while let Some(next) = s.next_meaningful(end) {
        if s.is_punct(Some(next), b"[") {
            end = s.match_forward(next)?;
            // a call in the offset would run once instead of twice
            if (next..end).any(|j| s.is_any_punct(Some(j), &[b"(", b"++", b"--", b"="])) {
                return None;
            }
        } else if s.is_any_punct(Some(next), &[b"->", b"?->", b"::"]) {
            end = s.next_meaningful(next)?;
            while s.at(end).is(Kind::Variable, b"$") {
                end = s.next_meaningful(end)?;
            }
            if s.is_punct(Some(end), b"{") {
                end = s.match_forward(end)?;
            }
        } else {
            break;
        }
    }
    Some(end)
}

/// What is left of the "=" at i is the same as start..=end.
fn is_assigned(s: &Stream, i: usize, start: usize, end: usize) -> bool {
    let mut left = s.prev_meaningful(i);
    for right in (start..=end).rev().filter(|&j| !s.at(j).is_trivia()) {
        let Some(l) = left.filter(|&l| s.at(l).value == s.at(right).value) else {
            return false;
        };
        left = s.prev_meaningful(l);
    }
    !left.is_some_and(|l| {
        s.at(l).is(Kind::Variable, b"$") || s.is_any_punct(Some(l), &[b"->", b"?->", b"::", b"\\"])
    })
}

fn has_other_operator(s: &Stream, operator: usize) -> bool {
    let mut i = operator + 1;
    while i < s.len() && !s.is_punct(Some(i), b";") {
        if s.is_any_punct(Some(i), OPERATORS) {
            return true;
        }
        i = string_end(s, i).unwrap_or(i) + 1;
    }
    false
}

/// An operator after this one takes its result as an operand: "$a % 2 === 0".
fn binds_looser(s: &Stream, operator: usize) -> bool {
    let is_bitwise = s.is_any_punct(Some(operator), &[b"&", b"|", b"^"]);
    let is_concat = s.is_punct(Some(operator), b".");
    let mut i = operator + 1;
    while i < s.len() {
        if s.kind(i) == Kind::Punct {
            match &*s.at(i).value {
                b"(" | b"[" | b"{" => i = s.match_forward(i).unwrap_or(i),
                b")" | b"]" | b"}" | b"," | b";" => return false,
                b"?" | b"&&" | b"||" => return true,
                b"==" | b"!=" | b"<>" | b"===" | b"!==" | b"<" | b">" | b"<=" | b">=" | b"|>"
                    if !is_bitwise =>
                {
                    return true;
                }
                b"." if !is_bitwise && !is_concat => return true,
                _ => {}
            }
        } else if s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]) || s.kind(i) == Kind::CloseTag
        {
            return false;
        }
        i = string_end(s, i).unwrap_or(i) + 1;
    }
    false
}
