use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{after_close_tag, has_open_tag, is_blank, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the "?>" at the end of a file of only PHP code.
pub struct Psr2ClosingTagSniff;

impl Fixer for Psr2ClosingTagSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\ClosingTagSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Files/ClosingTagSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let has_html = s
            .tokens()
            .iter()
            .any(|t| t.kind == Kind::InlineHtml && !is_empty(&t.value));
        !has_html && has_open_tag(s, false) && remove_final_close_tag(s)
    }
}

fn is_empty(v: &[u8]) -> bool {
    v.iter().all(|&c| is_blank(c) || matches!(c, b'\r' | b'\n'))
}

/// Replaces a "?>" that ends the file with a line break and, where the statement
/// before it needs one, a ";".
pub(super) fn remove_final_close_tag(s: &mut Stream) -> bool {
    let last = s.tokens().iter().rposition(|t| !is_empty(&t.value));
    let Some(last) = last.filter(|&i| s.kind(i) == Kind::CloseTag) else {
        return false;
    };
    let end = line_end(s);
    if last + 1 < s.len() {
        s.set_value(last + 1, after_close_tag(&s.at(last + 1).value).to_vec());
    }
    s.set_value(last, end);
    if let Some(prev) = s.prev_meaningful(last).filter(|&p| !ends_statement(s, p)) {
        s.set_value(prev, [&s.at(prev).value[..], b";"].concat());
    }
    true
}

fn ends_statement(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    match t.value.as_slice() {
        b"<?=" => false,
        b";" => true,
        b"}" => s
            .match_backward(i)
            .is_none_or(|open| !closes_expression(s, open)),
        _ => t.kind == Kind::OpenTag,
    }
}

/// The "{" at open belongs to a closure, anonymous class, match, dynamic
/// name or group import, so a ";" has to follow its "}".
fn closes_expression(s: &Stream, open: usize) -> bool {
    if let Some(owner) = s.brace_owner(open) {
        return s.is_keyword(Some(owner), b"match")
            || s.is_anonymous_class(owner)
            || is_closure(s, owner);
    }
    s.prev_meaningful(open).is_some_and(|p| {
        matches!(
            s.at(p).value.as_slice(),
            b"->" | b"?->" | b"::" | b"$" | b"\\"
        )
    })
}

fn is_closure(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = next.and_then(|n| s.next_meaningful(n));
    }
    s.is_keyword(Some(i), b"function") && s.is_punct(next, b"(")
}
