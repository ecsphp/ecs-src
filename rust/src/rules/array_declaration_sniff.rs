use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::parens;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts each value of an array on its own line, with aligned keys, arrows and values.
pub struct ArrayDeclarationSniff;

impl Fixer for ArrayDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Arrays/ArrayDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| f.array_brackets(i).is_some(), process)
    }
}

/// The brackets of an array and the token that it starts with.
struct Array {
    start: usize,
    open: usize,
    close: usize,
}

struct Entry {
    value: Option<usize>,
    key: Option<Key>,
}

#[derive(Clone, Copy)]
struct Key {
    start: usize,
    length: usize,
    arrow: usize,
}

fn process(f: &PhpcsFixer, start: usize) {
    let Some((open, close)) = f.array_brackets(start) else {
        return;
    };
    if open == start {
        if is_foreach_target(f, start) {
            return;
        }
    } else {
        if f.orig(start) != b"array" {
            f.replace(start, b"array");
        }
        let has_comment = (start + 1..open).any(|i| !f.is_space(i));
        if open != start + 1 && !has_comment {
            clear(f, start + 1, open);
        }
    }
    let array = Array { start, open, close };
    if f.next_non_space(open + 1) == Some(close) {
        if close - open != 1 {
            clear(f, open + 1, close);
        }
    } else if f.line(open) == f.line(close) {
        fix_one_line(f, &array);
    } else {
        fix_lines(f, &array);
    }
}

fn clear(f: &PhpcsFixer, start: usize, end: usize) {
    f.changeset(|| (start..end).for_each(|i| f.clear(i)));
}

/// The array is what a "foreach (... as [$a, $b])" assigns to.
fn is_foreach_target(f: &PhpcsFile, i: usize) -> bool {
    let scopes = f.scopes();
    scopes.paren(i).is_some_and(|open| {
        let owner = scopes.paren_owner(open);
        owner.is_some_and(|owner| scopes.codes[owner] == "foreach")
            && f.next(open + 1, |j| f.is_keyword(j, b"as"))
                .is_some_and(|word| word < i)
    })
}

/// Puts exactly one space behind the token.
fn space_after(f: &PhpcsFixer, i: usize) {
    if !f.is_space(i + 1) {
        f.append(i, b" ");
    } else if f.length(i + 1) != 1 {
        f.replace(i + 1, b" ");
    }
}

fn fix_one_line(f: &PhpcsFixer, array: &Array) {
    let mut commas = Vec::new();
    let mut i = array.open + 1;
    while i < array.close {
        if f.is(i, b"(") {
            i = f.closer(i).unwrap_or(i);
        } else if f.is(i, b",") {
            if f.next_non_space(i + 1) == Some(array.close) {
                f.clear(i);
            } else {
                commas.push(i);
            }
        }
        i += 1;
    }
    for arrow in (array.open + 1..array.close).filter(|&i| f.scopes().codes[i] == "=>") {
        if !f.is_space(arrow - 1) {
            f.prepend(arrow, b" ");
        } else if f.length(arrow - 1) != 1 {
            f.replace(arrow - 1, b" ");
        }
        space_after(f, arrow);
    }
    if commas.is_empty() {
        return;
    }
    let around = f.scopes().paren(array.start).and_then(|p| f.partner(p));
    if around.is_none_or(|close| f.line(close) != f.line(array.start)) {
        f.changeset(|| {
            f.append(array.open, f.eol);
            if f.is_space(array.close - 1) {
                f.replace(array.close - 1, f.eol);
            } else {
                f.prepend(array.close, f.eol);
            }
        });
        return;
    }
    for comma in commas {
        space_after(f, comma);
        if f.is_space(comma - 1) {
            f.clear(comma - 1);
        }
    }
}

/// Puts the token at a column, with its spaces in the token before.
fn indent(f: &PhpcsFixer, i: usize, width: usize) {
    if f.column(i) == 1 || !f.is_space(i - 1) {
        f.append(i - 1, &spaces(width));
    } else {
        f.replace(i - 1, spaces(width));
    }
}

fn break_before(f: &PhpcsFixer, i: usize) {
    if f.is_space(i - 1) {
        f.replace(i - 1, f.eol);
    } else {
        f.prepend(i, f.eol);
    }
}

fn fix_lines(f: &PhpcsFixer, array: &Array) {
    let column = f.column(array.start);
    let last = f.prev_non_space(array.close).unwrap_or(array.open);
    if f.line(last) == f.line(array.close) {
        f.prepend(array.close, f.eol);
    } else if f.column(array.close) != column {
        indent(f, array.close, column - 1);
    }
    let Some(entries) = Entries::of(f, array) else {
        return;
    };
    if entries.is_single_value(f, array) {
        let is_comment = |i: usize| f.kind(i) == Kind::Comment || f.is_annotation(i);
        if !(array.open + 1..array.close).any(is_comment) {
            f.changeset(|| {
                let inside = array.open + 1..array.close;
                inside
                    .clone()
                    .take_while(|&i| f.is_space(i))
                    .for_each(|i| f.clear(i));
                inside
                    .rev()
                    .take_while(|&i| f.is_space(i))
                    .for_each(|i| f.clear(i));
            });
        }
        return;
    }
    let entries = entries.all;
    if entries.iter().any(|entry| entry.key.is_some()) {
        let keys = entries.iter().filter_map(|e| Some((e.key?, e.value?)));
        let width = entries.iter().filter_map(|e| Some(e.key?.length)).max();
        for (key, value) in keys {
            align(f, array, key, value, width.unwrap_or(0));
        }
    } else if !entries.is_empty() {
        place_values(f, array, &entries);
    }
}

struct Entries {
    all: Vec<Entry>,
    /// The last comma, arrow or value.
    last: usize,
}

impl Entries {
    /// None when only some of the values have a key.
    fn of(f: &PhpcsFixer, array: &Array) -> Option<Self> {
        let scopes = f.scopes();
        let depth = |i: usize| parens(f, i).count();
        let array_depth = depth(array.start) + usize::from(array.open != array.start);
        let mut all: Vec<Entry> = Vec::new();
        let mut last = array.open;
        let (mut has_keys, mut has_values) = (false, false);
        let mut i = array.start;
        while i + 1 < array.close {
            i += 1;
            if f.is(i, b"(") && i != array.open {
                i = f.closer(i).unwrap_or(i);
                continue;
            }
            let brackets = f.array_brackets(i);
            if brackets.is_some() || holds_statements(f, i) {
                if scopes.codes[last] != "=>" {
                    all.push(Entry {
                        value: Some(i),
                        key: None,
                    });
                    last = i;
                }
                let end = brackets.map(|b| b.1).or(scopes.scopes[i].closer);
                let Some(end) = end else {
                    continue;
                };
                let Some(next) = f.next_non_space(end + 1) else {
                    break;
                };
                i = next - 1;
                if f.is(next, b",") {
                    i = next;
                    last = next;
                }
                continue;
            }
            if f.is(i, b",") {
                if depth(i) > array_depth {
                    continue;
                }
                if has_keys && f.is(last, b",") {
                    i = f.next_effective(last + 1)?;
                    if !f.is(i, b"...") {
                        return None;
                    }
                }
                if !has_keys {
                    remove_space_before_comma(f, i);
                    let value = f.next_effective(last + 1).filter(|&value| value < i);
                    all.push(Entry { value, key: None });
                    if !f.is(f.prev_effective(i - 1), b"...") {
                        has_values = true;
                    }
                }
                last = i;
            } else if scopes.codes[i] == "=>" {
                if has_values {
                    return None;
                }
                has_keys = true;
                let end = f.prev_non_space(i)?;
                let start = scopes.start_of_statement(f, end);
                all.push(Entry {
                    value: f.next_effective(i + 1).filter(|&value| value < array.close),
                    key: Some(Key {
                        start,
                        length: (start..=end).map(|j| f.length(j)).sum(),
                        arrow: i,
                    }),
                });
                last = i;
            }
        }
        Some(Entries { all, last })
    }

    fn is_single_value(&self, f: &PhpcsFile, array: &Array) -> bool {
        let is_single = match self.all.as_slice() {
            [] => true,
            [entry] if f.is(self.last, b",") => {
                let mut rest = entry.value.unwrap_or(0) + 1..array.close;
                rest.all(|i| f.is_empty(i) || f.is(i, b","))
            }
            _ => false,
        };
        is_single && !(array.open + 1..array.close - 1).any(|i| f.toks[i].heredoc)
    }
}

/// The token starts a closure, an arrow function or a "match".
fn holds_statements(f: &PhpcsFile, i: usize) -> bool {
    matches!(f.scopes().codes[i], "fn" | "match") || is_closure(f, i)
}

fn is_closure(f: &PhpcsFile, i: usize) -> bool {
    f.is_keyword(i, b"function") && f.is_closure(i)
}

fn ends_heredoc(f: &PhpcsFile, i: Option<usize>) -> bool {
    i.is_some_and(|i| f.scopes().codes[i] == "end_heredoc")
}

fn remove_space_before_comma(f: &PhpcsFixer, comma: usize) {
    if !f.is_space(comma - 1) {
        return;
    }
    let prev = f.prev_effective(comma);
    let is_behind_heredoc = ends_heredoc(f, prev) && f.line(comma - 1) != f.line(comma);
    if !is_behind_heredoc && prev == f.prev_non_space(comma) {
        f.clear(comma - 1);
    }
}

fn place_values(f: &PhpcsFixer, array: &Array, entries: &[Entry]) {
    let last = entries.last().and_then(|entry| entry.value).unwrap_or(0);
    let end = f.prev_effective(array.close).filter(|&end| end >= last);
    if !f.is(end, b",") {
        f.append(end.unwrap_or(0), b",");
    }
    let is_cast =
        |i: usize| f.kind(i) == Kind::Punct && f.orig(i).len() > 1 && f.orig(i)[0] == b'(';
    let before = |i: usize| {
        let prev = f.prev(i, |j| !f.is_space(j) && !f.is(j, b",") && !is_cast(j));
        prev.filter(|&j| j > array.open)
    };
    let width = f.column(array.start);
    for mut value in entries.iter().filter_map(|entry| entry.value) {
        if is_closure(f, value) || f.scopes().codes[value] == "fn" {
            value = before(value)
                .filter(|&j| f.is_keyword(j, b"static"))
                .unwrap_or(value);
        }
        let prev = before(value).unwrap_or(array.start);
        if f.line(prev) == f.line(value) {
            break_before(f, value);
        } else if f.is_space(value - 1) {
            let first = f.first_text_on_line(value);
            if f.column(first) != width + 1 {
                indent(f, first, width);
            }
        }
    }
}

/// Aligns a key, its arrow and its value, and puts a comma behind it.
fn align(f: &PhpcsFixer, array: &Array, key: Key, value: usize, width: usize) {
    let column = f.column(key.start);
    let prev = f.prev(key.start, |i| !f.is_space(i) && !f.is(i, b","));
    let prev = prev.filter(|&i| i > array.open).unwrap_or(array.start);
    if f.line(prev) == f.line(key.start) {
        break_before(f, key.start);
        return;
    }
    if column != f.column(array.start) + 1 && key.start - 1 != array.open {
        indent(f, key.start, f.column(array.start));
    }
    let arrow_column = column + width + 1;
    if f.column(key.arrow) != arrow_column {
        let key_end = column + key.length;
        pad(f, key.arrow, key_end, arrow_column);
        return;
    }
    let value_column = arrow_column + 3;
    if f.column(value) != value_column {
        let arrow_end = arrow_column + 2;
        if f.column(value) < arrow_end {
            let prev = f.prev_non_space(value).unwrap_or(0);
            f.changeset(|| {
                (prev + 1..value).for_each(|i| f.clear(i));
                f.replace(value - 1, spaces(1));
            });
        } else {
            pad(f, value, arrow_end, value_column);
        }
    }
    place_comma(f, array, value);
}

/// Moves the token to a column, with spaces from the end of the one before.
fn pad(f: &PhpcsFixer, i: usize, from: usize, to: usize) {
    if f.column(i) == from {
        f.append(i - 1, &spaces(to - from));
    } else {
        f.replace(i - 1, spaces(to - from));
    }
}

fn place_comma(f: &PhpcsFixer, array: &Array, value: usize) {
    let end = f.scopes().end_of_statement(f, value);
    let (value_end, comma) = if f.is(end, b",") {
        let value_end = f.prev_effective(end).filter(|&i| i >= value);
        (value_end.unwrap_or(value), Some(end))
    } else {
        let next = f.next_effective(end + 1);
        (end, next.filter(|&i| i < array.close && f.is(i, b",")))
    };
    let is_heredoc = ends_heredoc(f, Some(value_end));
    let line = f.line(value_end) + usize::from(is_heredoc);
    // the sniff breaks the code when the comma is on the last line of the heredoc
    let is_in_place =
        |comma| f.line(comma) == line || (is_heredoc && f.line(comma) == f.line(value_end));
    if !comma.is_some_and(is_in_place) {
        let next_line = f.next(value + 1, |i| f.line(i) > line);
        let next_line = next_line.map_or(array.close + 1, |i| i.min(array.close + 1));
        f.changeset(|| {
            f.prepend(next_line - 1, b",");
            if let Some(comma) = comma {
                f.clear(comma);
            }
        });
    }
    if let Some(comma) = comma
        && f.is_space(comma - 1)
        && !ends_heredoc(f, f.prev_effective(comma))
    {
        f.clear(comma - 1);
    }
}
