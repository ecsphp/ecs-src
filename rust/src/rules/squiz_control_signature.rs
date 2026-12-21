use crate::array_items::set_space_after;
use crate::calls::{punct, relex, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::is_one_column;
use crate::interpolation::code_tokens;
use crate::phpcs::{is_blank, line_end};
use crate::stream::Stream;
use crate::token::{Kind, Token};

const WITH_CONDITION: &[&[u8]] = &[
    b"if", b"elseif", b"for", b"foreach", b"while", b"switch", b"catch", b"match",
];

const WITHOUT_CONDITION: &[&[u8]] = &[b"try", b"finally", b"do", b"else"];

/// One space after a control keyword, after its condition and between a "}" and
/// "else", "catch", ...; the body starts on the line after the "{".
pub struct SquizControlSignature;

impl Fixer for SquizControlSignature {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ControlSignatureSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let keywords = code_tokens(s).into_iter().filter(|&i| {
            s.is_any_keyword(Some(i), WITH_CONDITION)
                || s.is_any_keyword(Some(i), WITHOUT_CONDITION)
        });
        let mut changed = false;
        // from the end, so that the indexes stay valid
        for i in keywords.collect::<Vec<_>>().into_iter().rev() {
            changed |= fix_keyword(s, i);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_keyword(s: &mut Stream, i: usize) -> bool {
    let Some(next) = s.next_meaningful(i) else {
        return false;
    };
    let mut changed = false;
    let mut opener = Some(next);
    if s.is_any_keyword(Some(i), WITH_CONDITION) {
        let close = s
            .match_forward(next)
            .filter(|_| s.is_punct(Some(next), b"("));
        opener = close.and_then(|close| s.next_meaningful(close));
        if let Some(close) = close
            && s.is_keyword(Some(i), b"while")
            && s.is_punct(opener, b";")
            && s.is_phpcs_space(close + 1)
        {
            s.remove_at(close + 1);
            opener = None;
            changed = true;
        }
        if let (Some(close), Some(open)) = (close, opener)
            && s.is_any_punct(opener, &[b"{", b":"])
        {
            let spaced = space_before_opener(s, close, open);
            changed |= spaced.is_some();
            opener = spaced.or(opener);
        }
    }
    let is_alternative = s.is_punct(opener, b":");
    if let Some(open) = opener.filter(|_| is_alternative || s.is_punct(opener, b"{")) {
        changed |= break_after_opener(s, open);
    }
    changed |= set_space_after(s, i, b" ");
    let follows_brace = s.is_any_keyword(Some(i), &[b"else", b"elseif", b"catch", b"finally"])
        && !is_alternative
        || s.is_keyword(Some(i), b"while") && s.do_of_while(i).is_some();
    if follows_brace
        && let Some(close) = s.prev_non_whitespace(i)
        && s.is_punct(Some(close), b"}")
        && !is_one_column(s, close + 1)
    {
        changed |= set_space_after(s, close, b" ");
    }
    changed
}

/// One space between the ")" and the "{" or ":". The opener moves ahead of a
/// comment in between. Returns the new index of the opener when it changes.
fn space_before_opener(s: &mut Stream, close: usize, open: usize) -> Option<usize> {
    if !s.has_comment(close, open) {
        if open == close + 2 && is_one_column(s, close + 1) {
            return None;
        }
        set_space_after(s, close, b" ");
        return Some(close + 2);
    }
    let next = s.next_non_whitespace(open);
    let breaks_line = |from: usize, to: usize| s.tokens()[from..to].iter().any(Token::has_newline);
    if breaks_line(close + 1, open) && next.is_some_and(|next| breaks_line(open + 1, next)) {
        s.remove_at(open + 1);
    }
    let opener = s.at(open).value.to_vec();
    s.remove_at(open);
    s.insert_slice_at(close + 1, vec![space(), punct(&opener)]);
    Some(close + 2)
}

fn break_after_opener(s: &mut Stream, open: usize) -> bool {
    let is_blank_html = |v: &[u8]| v.iter().all(|&c| is_blank(c) || matches!(c, b'\r' | b'\n'));
    for t in &s.tokens()[open + 1..] {
        let starts_line = match t.kind {
            Kind::InlineHtml if !is_blank_html(&t.value) => {
                let text = t.value.iter().position(|c| !c.is_ascii_whitespace());
                let before = &t.value[..text.unwrap_or(0)];
                if !before.contains(&b'\n') {
                    break;
                }
                true
            }
            Kind::Whitespace | Kind::Comment | Kind::DocComment | Kind::InlineHtml => {
                t.has_newline()
            }
            Kind::CloseTag => false,
            _ => break,
        };
        if starts_line {
            return false;
        }
    }
    let end = line_end(s);
    if s.kind(open + 1) == Kind::Whitespace {
        s.set_value(open + 1, end);
    } else {
        s.insert_at(open + 1, Token::new(Kind::Whitespace, end));
    }
    true
}
