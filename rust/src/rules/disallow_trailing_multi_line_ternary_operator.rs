use super::ternary_operator_spaces::{is_nullable_type, is_type_colon};
use crate::array_items::{line_indent, set_space_after};
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::{code_tokens, string_end};
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Moves the "?" and ":" of a ternary from the end of a line to the start of
/// the next one.
pub struct DisallowTrailingMultiLineTernaryOperator;

impl Fixer for DisallowTrailingMultiLineTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowTrailingMultiLineTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/DisallowTrailingMultiLineTernaryOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !code_tokens(s).into_iter().any(|i| is_trailing(s, i)) {
            return false;
        }
        let end = line_end(s);
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if is_trailing(s, i)
                && let Some(or_else) = else_of(s, i)
                && !has_comment_before(s, i)
                && !has_comment_before(s, or_else)
            {
                let line_start = [end, &indent_below(s, i)].concat();
                move_to_next_line(s, or_else, &line_start);
                i = move_to_next_line(s, i, &line_start);
                changed = true;
            }
            i = string_end(s, i).unwrap_or(i) + 1;
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn is_trailing(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"?") && ends_line(s, i) && !is_nullable_type(s, i) && !is_moved(s, i)
}

/// "? // comment" at the start of a line, which a move would only indent more.
fn is_moved(s: &Stream, i: usize) -> bool {
    s.next_non_whitespace(i) != s.next_meaningful(i)
        && (s.at(i - 1).has_newline() || s.at(i - 1).is_line_comment())
}

fn ends_line(s: &Stream, i: usize) -> bool {
    s.next_meaningful(i).is_some_and(|next| {
        !s.is_punct(Some(next), b":") && s.tokens()[i + 1..next].iter().any(Token::has_newline)
    })
}

/// Like the sniff, the first ":" in the same function, also when it belongs to a
/// ternary inside.
fn else_of(s: &Stream, then: usize) -> Option<usize> {
    let mut i = then + 1;
    while i < s.len() {
        if s.is_any_punct(Some(i), &[b"(", b"["]) || opens_function(s, i) {
            i = s.match_forward(i)?;
        } else if s.is_punct(Some(i), b":") && !is_type_colon(s, i) {
            return Some(i);
        }
        i = string_end(s, i).unwrap_or(i) + 1;
    }
    None
}

fn opens_function(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{") && !s.is_keyword(s.brace_owner(i), b"match")
}

/// One level more than the line of the token at i; slevomat makes tabs of it.
fn indent_below(s: &Stream, i: usize) -> Vec<u8> {
    let indent = [&line_indent(s, i)[..], b"    "].concat();
    let tabs = indent.iter().take_while(|&&c| c == b'\t').count();
    let spaces = indent[tabs..].iter().take_while(|&&c| c == b' ').count();
    let mut out = vec![b'\t'; tabs + spaces / 4];
    out.extend_from_slice(&indent[tabs + spaces / 4 * 4..]);
    out
}

fn has_comment_before(s: &Stream, i: usize) -> bool {
    s.prev_non_whitespace(i) != s.prev_meaningful(i)
}

/// Returns the new index of the token.
fn move_to_next_line(s: &mut Stream, i: usize, line_start: &[u8]) -> usize {
    set_space_after(s, i, b" ");
    if s.kind(i - 1) == Kind::Whitespace {
        s.set_value(i - 1, line_start);
        return i;
    }
    s.insert_at(i, Token::new(Kind::Whitespace, line_start));
    i + 1
}
