use super::no_superfluous_elseif::is_superfluous_else;
use crate::calls::{ident, punct, space};
use crate::conditions::is_boolean_literal;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::statements::condition;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// "if ($a) { return true; } return false;" -> "return (bool) ($a);"
pub struct SimplifiedIfReturn;

impl Fixer for SimplifiedIfReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\SimplifiedIfReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/SimplifiedIfReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if let Some((cleared, semicolon, is_negated)) = returns(s, i) {
                for j in cleared.into_iter().rev() {
                    s.clear_and_merge_space(j);
                }
                remove_space_before(s, semicolon);
                let mut tokens = vec![Token::new(Kind::Keyword, b"return"), space()];
                if is_negated {
                    tokens.push(punct(b"!"));
                } else {
                    tokens.extend([punct(b"("), ident(b"bool"), punct(b")")]);
                }
                s.replace_range(i, i, tokens);
                changed = true;
            }
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

/// The tokens after the condition of the if at i, the last ";", and whether the
/// result is the opposite of the condition.
fn returns(s: &Stream, i: usize) -> Option<(Vec<usize>, usize, bool)> {
    if !s.is_any_keyword(Some(i), &[b"if", b"elseif"])
        || s.is_punct(s.prev_meaningful(i), b")")
        || !earlier_branches_leave(s, i)
    {
        return None;
    }
    let (_, close) = condition(s, i)?;
    let mut found = Vec::new();
    let mut next = s.next_meaningful(close)?;
    if s.is_punct(Some(next), b"{") {
        found.push(next);
        next = s.next_meaningful(next)?;
    }
    let first = returned_boolean(s, next)?;
    found.extend(first);
    next = s.next_meaningful(first[2])?;
    if s.is_punct(Some(next), b"}") {
        found.push(next);
        next = s.next_meaningful(next)?;
    }
    let second = returned_boolean(s, next)?;
    let is_false = |i: usize| s.at(i).value.eq_ignore_ascii_case(b"false");
    if is_false(first[1]) == is_false(second[1]) {
        return None;
    }
    found.extend(&second[..2]);
    Some((found, second[2], is_false(first[1])))
}

/// "return", "true" or "false", and ";"
fn returned_boolean(s: &Stream, i: usize) -> Option<[usize; 3]> {
    let value = s
        .next_meaningful(i)
        .filter(|&value| s.is_keyword(Some(i), b"return") && is_boolean_literal(s, value))?;
    let end = s.next_meaningful(value)?;
    s.is_punct(Some(end), b";").then_some([i, value, end])
}

/// The return after an "elseif" or "else if" is also reached from the branches
/// before it, so they all have to end with "return" and alike.
fn earlier_branches_leave(s: &Stream, i: usize) -> bool {
    let else_index = if s.is_keyword(Some(i), b"if") {
        s.prev_meaningful(i)
    } else {
        Some(i)
    };
    else_index
        .filter(|_| s.is_any_keyword(else_index, &[b"else", b"elseif"]))
        .is_none_or(|k| is_superfluous_else(s, k))
}

/// Keeps the line break that ends a comment.
fn remove_space_before(s: &mut Stream, i: usize) {
    let Some(at) = (0..i).rev().find(|&j| !s.at(j).value.is_empty()) else {
        return;
    };
    if s.kind(at) != Kind::Whitespace {
        return;
    }
    if at > 0 && s.at(at - 1).is_line_comment() {
        let v = &s.at(at).value;
        let end = v.iter().position(|&c| c == b'\n').map_or(0, |end| end + 1);
        let kept = v[..end].to_vec();
        s.set_value(at, kept);
    } else {
        s.clear(at);
    }
}
