//! The checks of doc comments of functions and properties that PEAR's and
//! Squiz' sniffs share.

use crate::phpcs_file::{DocPart, PhpcsFile, find, trim};
use crate::phpcs_fixer::PhpcsFixer;
use crate::text::is_space;
use crate::token::Kind;

/// The token that has to be the end of the doc comment of the function whose
/// keyword is at i.
pub fn doc_end(f: &PhpcsFile, i: usize) -> Option<usize> {
    let is_skipped = |j: usize| {
        f.is_space(j)
            || f.is_any_keyword(
                j,
                &[
                    b"private",
                    b"public",
                    b"protected",
                    b"abstract",
                    b"static",
                    b"final",
                ],
            )
    };
    let mut end = f.prev(i, |j| !is_skipped(j))?;
    while f.kind(end) == Kind::AttributeEnd {
        end = f.prev(f.partner(end)?, |j| !is_skipped(j))?;
    }
    // a comment behind code
    if f.is_plain_comment(end)
        && let Some(prev) = f.prev(end, |j| !is_skipped(j))
        && f.line(prev) == f.line(end)
    {
        end = prev;
    }
    Some(end)
}

/// The doc comment that ends at end starts with {@inheritdoc}.
pub fn is_inherited(f: &PhpcsFile, end: usize) -> bool {
    let is_content = |&i: &usize| matches!(f.doc(i), Some(DocPart::Tag | DocPart::Text));
    let first = (f.doc_opener(end)..end).find(is_content);
    first.is_some_and(|i| {
        f.content(i)
            .trim_ascii()
            .eq_ignore_ascii_case(b"{@inheritdoc}")
    })
}

/// The doc comment of the function whose keyword is at i: its end and tags.
/// Removes the blank lines behind it.
pub fn function_doc(f: &PhpcsFixer, i: usize) -> Option<(usize, Vec<usize>)> {
    let end = doc_end(f, i).filter(|&end| f.doc(end) == Some(DocPart::Close))?;
    if f.line(end) + 1 != f.line(i) {
        clear_blank_lines(f, end + 1, i);
    }
    let start = f.doc_opener(end);
    let tags = (start..end).filter(|&j| f.doc(j) == Some(DocPart::Tag));
    Some((end, tags.collect()))
}

/// Removes the blank lines between start and end, but those in attributes.
pub fn clear_blank_lines(f: &PhpcsFixer, start: usize, end: usize) {
    let mut i = start;
    while i < end {
        if let Some(close) = f.attribute_closer(i) {
            i = close + 1;
            continue;
        }
        let is_blank = f.column(i) == 1 && f.is_space(i) && f.line(i) != f.line(i + 1);
        if !is_blank || f.is_annotation(i - 1) {
            i += 1;
            continue;
        }
        let Some(next) = f.next_non_space(i + 1) else {
            return;
        };
        f.changeset(|| {
            for j in (i..next).take_while(|&j| f.line(j) != f.line(next)) {
                f.clear(j);
            }
        });
        i = next + 1;
    }
}

/// The parts of the text after a @param.
#[derive(Default)]
pub struct Param<'a> {
    /// The type with the space after it.
    pub types: &'a [u8],
    pub variable: Option<&'a [u8]>,
    /// The space before the description, and the description.
    pub comment: Option<(&'a [u8], &'a [u8])>,
}

impl<'a> Param<'a> {
    pub fn new(v: &'a [u8]) -> Self {
        let starts_variable =
            |i: usize| matches!(v[i], b'$' | b'.' | b'\n') || v[i..].starts_with(b"&$");
        let start = (0..v.len()).find(|&i| starts_variable(i));
        let start = start.unwrap_or(v.len());
        let mut param = Param {
            types: &v[..start],
            ..Param::default()
        };
        let rest = &v[start..];
        let sigil = match rest {
            [b'.', b'.', b'.', b'$' | b'&', ..] => 3,
            _ => 0,
        };
        if !matches!(rest.get(sigil), Some(b'$' | b'&')) {
            return param;
        }
        let is_gap = |c: &u8| is_space(*c) || *c == 0x0b;
        let end = rest.iter().position(is_gap).unwrap_or(rest.len());
        if end <= sigil + 1 {
            return param;
        }
        let (variable, rest) = rest.split_at(end);
        param.variable = Some(variable);
        let gap = rest.iter().take_while(|c| is_gap(c)).count();
        if gap > 0 {
            let (gap, rest) = rest.split_at(gap);
            let line = rest.split(|&c| c == b'\n').next().unwrap_or(rest);
            param.comment = Some((gap, line));
        }
        param
    }
}

/// How many bytes of v are types like "int|array(string)".
pub fn type_len(v: &[u8], allows_underscore: bool) -> usize {
    let is_part = |c: &&u8| {
        c.is_ascii_alphanumeric()
            || matches!(c, b'\\' | b'[' | b']')
            || (allows_underscore && **c == b'_')
    };
    let mut len = 0;
    loop {
        let start = len + usize::from(v.get(len) == Some(&b'|'));
        let rest = &v[start..];
        let is_array = rest
            .get(..6)
            .is_some_and(|v| v.eq_ignore_ascii_case(b"array("));
        let array = find(rest, b")").filter(|_| is_array);
        let part = match array {
            Some(close) => close + 1,
            None => rest.iter().take_while(is_part).count(),
        };
        if part == 0 {
            return len;
        }
        len = start + part;
    }
}

/// The types joined by "|", each once and in its long form.
pub fn suggest_types(types: &[u8]) -> Vec<u8> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for name in types.split(|&c| c == b'|') {
        let name = suggest_type(name);
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out.join(&b'|')
}

/// Common::suggestType.
pub fn suggest_type(name: &[u8]) -> Vec<u8> {
    let lower = name.to_ascii_lowercase();
    let known: &[u8] = match lower.as_slice() {
        b"bool" | b"boolean" => b"boolean",
        b"double" | b"real" | b"float" => b"float",
        b"int" | b"integer" => b"integer",
        b"array()" | b"array" => b"array",
        b"mixed" | b"object" | b"string" | b"resource" | b"callable" => &lower,
        _ if find(&lower, b"array(").is_some() => return suggest_array(name, &lower),
        _ => name,
    };
    known.to_vec()
}

/// "array(int => bool)" in its long form.
fn suggest_array(name: &[u8], lower: &[u8]) -> Vec<u8> {
    let skip_space = |mut i: usize| {
        while name.get(i).is_some_and(|&c| is_space(c)) {
            i += 1;
        }
        i
    };
    if !lower.starts_with(b"array(") {
        return b"array".to_vec();
    }
    let start = skip_space(6);
    let is_key = |c: &&u8| !is_space(**c) && !matches!(c, b'^' | b'=' | b'>');
    let max = start + name[start..].iter().take_while(is_key).count();
    for end in (start..=max).rev() {
        let after = skip_space(end);
        let mut value = None;
        if name[after..].starts_with(b"=>") {
            let from = skip_space(after + 2);
            let line = name[from..].split(|&c| c == b'\n').next();
            let close = line.and_then(|line| line.iter().rposition(|&c| c == b')'));
            value = close.map(|close| &name[from..from + close]);
        }
        if value.is_none() && name.get(after) != Some(&b')') {
            continue;
        }
        let value = suggest_type(value.unwrap_or_default());
        let arrow: &[u8] = if value.is_empty() { b"" } else { b" => " };
        return [
            b"array(",
            &*suggest_type(&name[start..end]),
            arrow,
            &value,
            b")",
        ]
        .concat();
    }
    b"array".to_vec()
}

/// The text of the @param at tag, without the space around it.
pub fn param_text(f: &PhpcsFile, tag: usize) -> Option<&[u8]> {
    let is_text = tag + 2 < f.len() && f.doc(tag + 2) == Some(DocPart::Text);
    is_text.then(|| f.content(tag + 2))
}

/// The types of the @param, and the columns of space behind them.
pub fn split_types<'a>(param: &Param<'a>) -> (&'a [u8], usize) {
    let types = trim(param.types);
    (types, param.types.len() - types.len())
}

/// The tag has a text on its line.
pub fn has_text(f: &PhpcsFile, tag: usize, end: usize) -> bool {
    let text = (tag..end).find(|&i| f.doc(i) == Some(DocPart::Text) && !f.is_annotation(i));
    text.is_some_and(|text| f.line(text) == f.line(tag))
}

/// The first character of a valid text.
pub fn first_char(text: &[u8]) -> Option<char> {
    std::str::from_utf8(text).ok()?.chars().next()
}

/// The text starts with a small letter.
pub fn starts_lower(text: &[u8]) -> bool {
    first_char(text).is_some_and(char::is_lowercase)
}
