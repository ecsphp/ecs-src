use std::cmp::Ordering;
use std::ops::Range;

use crate::array_items::{opens_array, top_level};
use crate::class_statements::is_closure;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::in_strings;
use crate::phpcs::{expand_tabs, line_end};
use crate::statements::{spaces_to_tabs, with_joined_space};
use crate::stream::Stream;
use crate::token::Kind;

/// Sorts the items of an array on several lines by their keys.
pub struct AlphabeticallySortedByKeys;

impl Fixer for AlphabeticallySortedByKeys {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Arrays\AlphabeticallySortedByKeysSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Arrays/AlphabeticallySortedByKeysSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            // each turn sorts arrays that are one level deeper
            while sort_arrays(s) {
                changed = true;
            }
            changed
        })
    }
}

/// The part of a token that is on one line. A comment has the line break after it.
struct Piece {
    token: usize,
    kind: Kind,
    line: usize,
    /// Its place in the source
    range: Range<usize>,
    /// The column it starts at
    column: usize,
}

struct Item {
    /// The first and the last piece
    start: usize,
    end: usize,
    key: Vec<u8>,
    has_comma: bool,
    /// What stands before the item when it starts a line
    indent: Option<Vec<u8>>,
}

struct File<'a> {
    s: &'a Stream,
    source: Vec<u8>,
    pieces: Vec<Piece>,
    in_strings: Vec<bool>,
}

fn sort_arrays(s: &mut Stream) -> bool {
    let file = File::new(s);
    let mut out = Vec::new();
    let mut from = 0;
    let mut i = 0;
    while i < s.len() {
        if let Some(open) = array_open(s, i)
            && let Some(close) = s.match_forward(open)
            && !in_closure(s, open)
            && let Some(items) = file.unsorted_items(open, close)
        {
            out.extend_from_slice(&file.source[from..file.pieces[items[0].start].range.start]);
            from = file.pieces[items[items.len() - 1].end].range.end;
            out.extend(file.sorted(items, line_end(s)));
            i = close;
        }
        i += 1;
    }
    if from == 0 {
        return false;
    }
    out.extend_from_slice(&file.source[from..]);
    *s = Stream::from_source(&out);
    true
}

fn array_open(s: &Stream, i: usize) -> Option<usize> {
    if opens_array(s, i) {
        return Some(i);
    }
    s.next_meaningful(i)
        .filter(|&open| s.is_keyword(Some(i), b"array") && s.is_punct(Some(open), b"("))
}

/// Slevomat sees no keys right in the body of a closure.
fn in_closure(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth == 0 {
                return s.brace_owner(j).is_some_and(|owner| is_closure(s, owner));
            }
            depth -= 1;
        }
    }
    false
}

impl<'a> File<'a> {
    fn new(s: &'a Stream) -> Self {
        let mut pieces: Vec<Piece> = Vec::with_capacity(s.len());
        let (mut line, mut column, mut at) = (0, 0, 0);
        for (token, t) in s.tokens().iter().enumerate() {
            for part in t.value.split_inclusive(|&c| c == b'\n') {
                let range = at..at + part.len();
                at = range.end;
                let ends_line = part.ends_with(b"\n");
                match pieces.last_mut() {
                    Some(comment)
                        if ends_line
                            && comment.token + 1 == token
                            && s.at(comment.token).is_line_comment()
                            && comment.range.end == range.start
                            && part.trim_ascii().is_empty()
                            && comment.line == line =>
                    {
                        comment.range.end = range.end;
                    }
                    _ => pieces.push(Piece {
                        token,
                        kind: t.kind,
                        line,
                        range,
                        column,
                    }),
                }
                if ends_line {
                    line += 1;
                    column = 0;
                } else {
                    column = expand_tabs(part, column).1;
                }
            }
        }
        File {
            source: s.render(),
            in_strings: in_strings(s),
            s,
            pieces,
        }
    }

    /// The pieces from..to without tabs.
    fn text(&self, from: usize, to: usize) -> Vec<u8> {
        let pieces = self.pieces[from..to].iter();
        pieces
            .flat_map(|p| expand_tabs(&self.source[p.range.clone()], p.column).0)
            .collect()
    }

    fn piece_of(&self, token: usize) -> usize {
        self.pieces.partition_point(|p| p.token < token)
    }

    fn is_code(&self, piece: usize) -> bool {
        !self.s.at(self.pieces[piece].token).is_trivia()
    }

    fn next_code(&self, piece: usize) -> usize {
        let next = (piece..self.pieces.len()).find(|&i| self.is_code(i));
        next.unwrap_or(self.pieces.len() - 1)
    }

    /// The first piece of the line, and its first one that is no whitespace.
    fn line_start(&self, piece: usize) -> (usize, usize) {
        let line = self.pieces[piece].line;
        let before = self.pieces[..piece].iter().rev();
        let first = piece - before.take_while(|p| p.line == line).count();
        let filled = (first..piece).find(|&i| self.pieces[i].kind != Kind::Whitespace);
        (first, filled.unwrap_or(piece))
    }

    fn indent(&self, piece: usize) -> Vec<u8> {
        self.text(self.line_start(piece).0, piece)
    }

    /// The items of an array on several lines when all have keys and their order
    /// is wrong. An unpacked array has to stay where it is.
    fn unsorted_items(&self, open: usize, close: usize) -> Option<Vec<Item>> {
        let s = self.s;
        if self.s.tokens()[open..close]
            .iter()
            .all(|t| !t.has_newline())
        {
            return None;
        }
        let first = s.next_meaningful(open).filter(|&first| first != close)?;
        let commas: Vec<usize> = top_level(s, open, close)
            .filter(|&i| s.is_punct(Some(i), b","))
            .collect();
        let piece_of = |token: usize| self.piece_of(token);
        let last_of = |token: usize| self.pieces.partition_point(|p| p.token <= token) - 1;
        let (open_piece, first_piece, close_piece) =
            (piece_of(open), piece_of(first), piece_of(close));
        let next_line = (open_piece + 1..first_piece)
            .find(|&i| self.pieces[i].line > self.pieces[open_piece + 1].line);
        let indent = match self.pieces[open_piece].line < self.pieces[first_piece].line {
            true => self.indent(first_piece),
            false => Vec::new(),
        };
        let last = s.prev_meaningful(close)?;
        let has_last = !commas.contains(&last);
        let mut items = Vec::new();
        let mut start = next_line.unwrap_or(first_piece);
        for end in commas.into_iter().chain(has_last.then_some(last)) {
            let item_end = self.item_end(last_of(end), close_piece, &indent);
            items.push(self.item(start, item_end, piece_of(end))?);
            start = item_end + 1;
        }
        let is_sorted = items
            .windows(2)
            .all(|pair| compare_natural(&pair[0].key, &pair[1].key) != Ordering::Greater);
        (!is_sorted).then_some(items)
    }

    /// The comments behind an item belong to it, but for those that are
    /// indented like the first item.
    fn item_end(&self, piece: usize, close: usize, indent: &[u8]) -> usize {
        let pieces = &self.pieces;
        let next = self.next_code(piece + 1).min(close);
        let line = pieces[piece].line;
        if pieces[next].line == line {
            return next - 1;
        }
        let mut end = piece;
        let mut i = piece + 1;
        while i < next {
            if pieces[i].line == pieces[end].line {
                end = i;
                i += 1;
                continue;
            }
            let filled = (i..next).find(|&j| pieces[j].kind != Kind::Whitespace);
            let Some(comment) = filled.filter(|&j| pieces[j].kind == Kind::Comment) else {
                break;
            };
            if self.indent(comment) == indent {
                return i - 1;
            }
            let line = pieces[i].line;
            end = i + pieces[i..].iter().take_while(|p| p.line == line).count() - 1;
            i = end + 1;
        }
        end
    }

    /// None without a key.
    fn item(&self, start: usize, end: usize, last: usize) -> Option<Item> {
        let s = self.s;
        let token = |i: usize| self.pieces[i].token;
        let mut i = self.next_code(start);
        while !s.is_punct(Some(token(i)), b"=>") {
            if i >= end || s.is_keyword(Some(token(i)), b"fn") {
                return None;
            }
            let is_open = s.is_any_punct(Some(token(i)), &[b"(", b"[", b"{"]);
            let close = s.match_forward(token(i)).filter(|_| is_open);
            i = self.piece_of(close.unwrap_or(token(i)) + 1);
        }
        let arrow = i;
        let is_key = |i: &usize| self.pieces[*i].kind != Kind::Comment;
        let key: Vec<u8> = (start..arrow)
            .filter(is_key)
            .flat_map(|i| self.text(i, i + 1))
            .collect();
        let first = (start..=end).find(|&i| self.pieces[i].kind != Kind::Whitespace)?;
        let indent = (self.line_start(first).1 == first).then(|| self.indent(first));
        Some(Item {
            start,
            end,
            key: key.trim_ascii().to_vec(),
            has_comma: s.is_punct(Some(self.pieces[last].token), b","),
            indent,
        })
    }

    fn sorted(&self, mut items: Vec<Item>, eol: &[u8]) -> Vec<u8> {
        let count = |indent: &Option<Vec<u8>>| items.iter().filter(|i| i.indent == *indent).count();
        let most = items.iter().rev().max_by_key(|item| count(&item.indent));
        let indent = most.and_then(|item| item.indent.clone());
        items.sort_by(|a, b| compare_natural(&a.key, &b.key));
        let mut out = Vec::new();
        for item in items {
            let code = self.code(&item);
            if let Some(indent) = indent.as_ref().filter(|_| !code.starts_with(eol)) {
                out.extend(spaces_to_tabs(indent));
            }
            out.extend(code);
            out.extend_from_slice(eol);
        }
        out
    }

    /// The item with a comma, and with tabs for the spaces at the start of lines.
    fn code(&self, item: &Item) -> Vec<u8> {
        let last_code = (item.start..=item.end).rev().find(|&i| self.is_code(i));
        let mut out = Vec::new();
        for i in item.start..=item.end {
            let piece = &self.pieces[i];
            let is_string = self.in_strings[piece.token] || piece.kind == Kind::String;
            if is_string {
                out.extend_from_slice(&self.source[piece.range.clone()]);
            } else if piece.column == 0 {
                out.extend(spaces_to_tabs(&self.text(i, i + 1)));
            } else {
                out.extend(self.text(i, i + 1));
            }
            if !item.has_comma && Some(i) == last_code {
                out.push(b',');
            }
        }
        let is_blank = |c: &&u8| matches!(c, b' ' | b'\t');
        let start = out.iter().take_while(is_blank).count();
        out[start..].trim_ascii_end().to_vec()
    }
}

/// PHP's strnatcasecmp()
fn compare_natural(a: &[u8], b: &[u8]) -> Ordering {
    if a.is_empty() || b.is_empty() {
        return a.len().cmp(&b.len());
    }
    let (mut a, mut b) = (without_zeros(a), without_zeros(b));
    loop {
        a = a.trim_ascii_start();
        b = b.trim_ascii_start();
        let (digits_a, digits_b) = (digits(a), digits(b));
        if digits_a > 0 && digits_b > 0 {
            let (number_a, number_b) = (&a[..digits_a], &b[..digits_b]);
            let order = if number_a[0] == b'0' || number_b[0] == b'0' {
                number_a.cmp(number_b)
            } else {
                digits_a.cmp(&digits_b).then(number_a.cmp(number_b))
            };
            if order != Ordering::Equal {
                return order;
            }
            a = &a[digits_a..];
            b = &b[digits_b..];
            if a.is_empty() || b.is_empty() {
                return a.len().cmp(&b.len());
            }
        }
        let upper = |v: &[u8]| v.first().map_or(0, u8::to_ascii_uppercase);
        let order = upper(a).cmp(&upper(b));
        if order != Ordering::Equal {
            return order;
        }
        a = a.get(1..).unwrap_or_default();
        b = b.get(1..).unwrap_or_default();
        if a.is_empty() || b.is_empty() {
            return a.len().cmp(&b.len());
        }
    }
}

fn digits(v: &[u8]) -> usize {
    v.iter().take_while(|c| c.is_ascii_digit()).count()
}

fn without_zeros(v: &[u8]) -> &[u8] {
    let zeros = v.iter().take_while(|&&c| c == b'0').count();
    &v[zeros.min(digits(v).saturating_sub(1))..]
}
