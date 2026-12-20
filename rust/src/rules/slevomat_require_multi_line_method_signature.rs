use crate::array_items::{parameters, top_level};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{TAB_WIDTH, expand_tabs, line_end, spaces_to_tabs};
use crate::stream::Stream;
use crate::token::{Kind, Token};

const MIN_LINE_LENGTH: usize = 121;

/// Gives each parameter of a method signature over 120 characters its own line.
pub struct RequireMultiLineMethodSignature;

impl Fixer for RequireMultiLineMethodSignature {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireMultiLineMethodSignatureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"function")
                && let Some((open, close, line)) = long_signature(s, i)
                && s.in_class_like_body(i)
            {
                split(s, open, close, &line);
                changed = true;
            }
        }
        changed
    }
}

/// The parentheses, and the text from the start of the line.
fn long_signature(s: &Stream, function: usize) -> Option<(usize, usize, Vec<u8>)> {
    let mut name = s.next_meaningful(function)?;
    if s.is_punct(Some(name), b"&") {
        name = s.next_meaningful(name)?;
    }
    let (open, close) = parameters(s, name)?;
    let mut end = s.next_punct(function, &[b"{", b";"])?;
    if s.is_punct(Some(end), b"{") {
        end = s.prev_meaningful(end)?;
    }
    let mut line = Vec::new();
    for t in s.tokens()[..function].iter().rev() {
        let start = t.value.iter().rposition(|&c| c == b'\n');
        line.push(&t.value[start.map_or(0, |at| at + 1)..]);
        if start.is_some() {
            break;
        }
    }
    line.reverse();
    let mut line = line.concat();
    for t in &s.tokens()[function..=end] {
        if t.has_newline() {
            return None;
        }
        line.extend_from_slice(&t.value);
    }
    let line = expand_tabs(&line, 0).0;
    let spaces = line
        .windows(2)
        .filter(|w| *w == b"( " || *w == b" )")
        .count();
    (line.len() - spaces >= MIN_LINE_LENGTH).then_some((open, close, line))
}

fn split(s: &mut Stream, open: usize, close: usize, line: &[u8]) {
    let indent = line.iter().take_while(|&&c| c == b' ').count();
    let line_break = |width: usize| spaces_to_tabs(&[line_end(s), &b" ".repeat(width)].concat());
    let (before_item, before_close) = (line_break(indent + TAB_WIDTH), line_break(indent));
    let mut starts: Vec<usize> = top_level(s, open, close)
        .filter(|&i| s.is_punct(Some(i), b",") && s.next_meaningful(i) != Some(close))
        .collect();
    starts.insert(0, open);
    s.insert_at(close, Token::new(Kind::Whitespace, before_close));
    for start in starts.into_iter().rev() {
        if s.kind(start + 1) == Kind::Whitespace {
            s.remove_at(start + 1);
        }
        s.insert_at(start + 1, Token::new(Kind::Whitespace, before_item.clone()));
    }
}
