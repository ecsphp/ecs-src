use crate::calls::space;
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, line_breaks};
use crate::phpcs_operators::operators;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space around operators, instead of line breaks too.
pub struct SquizOperatorSpacingSniff;

impl Fixer for SquizOperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/OperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in operators(s, false).into_iter().rev() {
            changed |= fix_after(s, i);
            changed |= i > 0 && fix_before(s, i);
        }
        changed
    }
}

fn is_one_space(s: &Stream, i: usize) -> bool {
    !s.at(i).has_newline() && s.phpcs_width(i) == 1
}

fn set_space(s: &mut Stream, i: usize, v: &[u8]) -> bool {
    let is_new = s.at(i).value != v;
    if is_new {
        s.set_value(i, v);
    }
    is_new
}

fn fix_after(s: &mut Stream, i: usize) -> bool {
    let next = i + 1;
    if next >= s.len() {
        return false;
    }
    if s.kind(next) != Kind::Whitespace {
        if s.is_punct(Some(i), b"?") && s.is_punct(Some(next), b":") {
            return false;
        }
        s.insert_at(next, space());
        return true;
    }
    let keeps_comment_line = next + 1 < s.len()
        && s.at(next).has_newline()
        && s.at(next + 1).is_comment()
        && !s.is_punct(Some(i), b"&");
    if next + 1 >= s.len() || is_one_space(s, next) || keeps_comment_line {
        return false;
    }
    set_space(s, next, b" ")
}

fn fix_before(s: &mut Stream, i: usize) -> bool {
    let before = i - 1;
    if !s.is_phpcs_space(before) {
        if s.is_punct(Some(i), b":") && s.is_punct(Some(before), b"?") {
            return false;
        }
        s.insert_at(i, space());
        return true;
    }
    // what aligns assignments stays
    if is_assignment(s.at(i)) || s.is_punct(Some(i), b"=>") {
        return false;
    }
    let comment_end = s.comment_newline(before);
    if comment_end == 0 && is_one_space(s, before) {
        return false;
    }
    if s.is_punct(Some(i), b"&") {
        let v = &s.at(before).value;
        let kept = comment_end + before_last_line(&v[comment_end..]).len();
        let fixed = [&v[..kept], b" "].concat();
        return set_space(s, before, &fixed);
    }
    if before > 0 && s.at(before - 1).is_comment() {
        return false;
    }
    set_space(s, before, b" ")
}

/// v without its last line, which can be one that ends with a line break.
fn before_last_line(v: &[u8]) -> &[u8] {
    let tail = after_last_break(v);
    if !tail.is_empty() || line_breaks(v) == 0 {
        return &v[..v.len() - tail.len()];
    }
    let rest = v.strip_suffix(b"\n").unwrap_or(v);
    let rest = rest.strip_suffix(b"\r").unwrap_or(rest);
    &rest[..rest.len() - after_last_break(rest).len()]
}
