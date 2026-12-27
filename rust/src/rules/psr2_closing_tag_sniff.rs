use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{after_close_tag, has_open_tag, is_blank, line_end};
use crate::stream::Stream;
use crate::token::{Kind, Token};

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
    // no longer around a "?>", so it is one whitespace, and none of it is HTML
    let start = last - usize::from(last > 0 && s.kind(last - 1) == Kind::Whitespace);
    let mut space = s.tokens()[start..last]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect::<Vec<u8>>();
    let after: Vec<u8> = s.tokens()[last + 1..]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect();
    space.extend_from_slice(end);
    space.extend_from_slice(after_close_tag(&after));
    s.replace_range(
        start,
        s.len() - 1,
        vec![Token::new(Kind::Whitespace, space)],
    );
    if let Some(prev) = s.prev_meaningful(start).filter(|&p| !ends_statement(s, p)) {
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
