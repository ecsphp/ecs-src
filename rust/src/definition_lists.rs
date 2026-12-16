//! Definitions with several names: "const A = 1, B = 2;" and "public $a, $b;".

use crate::class_statements::line_before;
use crate::phpcs::is_doc_block;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// The ";" that ends the list at i and the commas between its items.
pub fn separators(s: &Stream, i: usize) -> Option<(usize, Vec<usize>)> {
    let mut commas = Vec::new();
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        if s.is_punct(Some(j), b";") {
            return Some((j, commas)).filter(|(_, commas)| !commas.is_empty());
        }
        if s.is_punct(Some(j), b",") {
            commas.push(j);
        } else if s.is_any_punct(Some(j), &[b"{", b"}", b")"]) {
            return None;
        }
        j = s.match_forward(j).unwrap_or(j);
    }
    None
}

/// The doc comment of the definition at i.
pub fn doc_comment(s: &Stream, i: usize) -> Option<usize> {
    (0..i)
        .rev()
        .take_while(|&j| !s.is_any_punct(Some(j), &[b";", b"{", b"}"]))
        .find(|&j| is_doc_block(s.at(j)))
}

/// What each definition of the list at i starts with: the indent and the
/// attributes on its line, but no code before it.
pub fn line_start(s: &Stream, i: usize) -> Vec<u8> {
    let line = line_before(s, i);
    let mut in_attribute = false;
    for j in (0..i).rev() {
        let t = s.at(j);
        match t.kind {
            Kind::AttributeEnd => in_attribute = true,
            Kind::AttributeStart => in_attribute = false,
            Kind::Whitespace if t.has_newline() && !in_attribute => return line,
            _ if t.has_newline() || !(in_attribute || t.is_trivia()) => break,
            _ => {}
        }
    }
    let blanks = line.iter().take_while(|c| matches!(c, b' ' | b'\t'));
    let blanks = blanks.count();
    line[..blanks].to_vec()
}

/// Ends the definition before each comma and starts the next one with head.
/// Comments next to the separators are lost, like in Slevomat's sniffs.
pub fn split(s: &mut Stream, semicolon: usize, commas: &[usize], head: &[u8]) {
    let before = s.prev_meaningful(semicolon).unwrap_or(semicolon);
    if before + 1 < semicolon {
        s.replace_range(before + 1, semicolon - 1, Vec::new());
    }
    for &comma in commas.iter().rev() {
        let start = s.prev_meaningful(comma).map_or(comma, |p| p + 1);
        let end = s.next_meaningful(comma).map_or(comma, |n| n - 1);
        s.replace_range(start, end, vec![Token::new(Kind::Unknown, head)]);
    }
}

/// Leaves one space between the tokens at i and next.
pub fn join(s: &mut Stream, i: usize, next: usize) {
    if next == i + 1 {
        s.insert_at(next, Token::new(Kind::Whitespace, b" "));
    } else {
        s.replace_range(i + 1, next - 1, vec![Token::new(Kind::Whitespace, b" ")]);
    }
}
