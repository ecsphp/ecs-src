use crate::calls::{punct, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds the missing parentheses of an instantiation, also of "new ($a)".
pub struct SlevomatNewWithParentheses;

impl Fixer for SlevomatNewWithParentheses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\NewWithParenthesesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/NewWithParenthesesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let ends: Vec<usize> = code_tokens(s)
            .into_iter()
            .filter(|&i| s.is_keyword(Some(i), b"new"))
            .filter_map(|i| class_end(s, i))
            .filter(|&end| !s.is_punct(s.next_meaningful(end), b"("))
            .collect();
        for &end in ends.iter().rev() {
            s.insert_slice_at(end + 1, vec![punct(b"("), punct(b")")]);
        }
        if !ends.is_empty() {
            relex(s);
        }
        !ends.is_empty()
    }
}

/// The last token of the class that the "new" at i creates; None for an
/// anonymous one.
pub(super) fn class_end(s: &Stream, i: usize) -> Option<usize> {
    let mut class = s.next_meaningful(i)?;
    while s.kind(class) == Kind::AttributeStart {
        class = s.next_meaningful(s.attribute_end(class)?)?;
    }
    if s.is_any_keyword(Some(class), &[b"class", b"readonly"]) {
        return None;
    }
    let mut end = if s.is_punct(Some(class), b"(") {
        s.match_forward(class)?
    } else if s.kind(class) == Kind::Variable {
        name_end(s, class)?
    } else {
        let mut end = class;
        let is_part = |n: usize| s.kind(n) == Kind::Ident || s.is_punct(Some(n), b"\\");
        while let Some(next) = s.next_non_whitespace(end).filter(|&n| is_part(n)) {
            end = next;
        }
        end
    };
    while let Some(next) = s.next_meaningful(end) {
        end = if s.is_punct(Some(next), b"[") {
            s.match_forward(next)?
        } else if s.is_any_punct(Some(next), &[b"->", b"?->", b"::"]) {
            name_end(s, s.next_meaningful(next)?)?
        } else {
            break;
        };
    }
    Some(end)
}

/// The end of "a", "$a", "$$a", "${...}" or "{...}" at i.
fn name_end(s: &Stream, i: usize) -> Option<usize> {
    if s.at(i).is(Kind::Variable, b"$") {
        return name_end(s, s.next_meaningful(i)?);
    }
    if s.is_punct(Some(i), b"{") {
        return s.match_forward(i);
    }
    matches!(s.kind(i), Kind::Variable | Kind::Ident | Kind::Keyword).then_some(i)
}
