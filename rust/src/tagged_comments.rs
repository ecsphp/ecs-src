//! Comments with @param, @return or @var, as Symplify's AbstractDocBlockFixer
//! edits them.

use crate::stream::Stream;
use crate::text::is_space;
use crate::token::{Kind, Token};

const TYPE_TAGS: &[&[u8]] = &[b"param", b"return", b"var"];

/// Runs edit over the comments with a type tag. It gets the index of the comment
/// and returns the new text. A comment left without text goes away.
pub fn edit_tagged_comments(
    s: &mut Stream,
    edit: impl Fn(&Stream, usize) -> Option<Vec<u8>>,
) -> bool {
    let has_tag = |i: &usize| find_tag(&s.at(*i).value, 0, TYPE_TAGS).is_some();
    let comments: Vec<usize> = (0..s.len())
        .filter(|&i| s.at(i).is_comment())
        .filter(has_tag)
        .collect();
    if comments.is_empty() || !is_candidate(s) {
        return false;
    }
    let mut changed = false;
    // from the end, so that indexes stay valid
    for i in comments.into_iter().rev() {
        if let Some(v) = edit(s, i).filter(|v| *v != s.at(i).value) {
            changed |= replace_comment(s, i, v);
        }
    }
    changed
}

/// Writes v to the comment at i, unless that leaves its start or end out.
fn replace_comment(s: &mut Stream, i: usize, v: Vec<u8>) -> bool {
    let is_space_at = |i: usize| i < s.len() && s.kind(i) == Kind::Whitespace;
    if is_empty_comment(&v) {
        if i > 0 && is_space_at(i - 1) && is_space_at(i + 1) {
            s.remove_at(i + 1);
        }
        s.remove_at(i);
        return true;
    }
    if s.at(i).is_line_comment() {
        s.set_value(i, v);
        return true;
    }
    if !is_block_comment(&v) {
        return false;
    }
    s.set(i, Token::new(Kind::DocComment, v));
    true
}

pub fn is_block_comment(v: &[u8]) -> bool {
    v.starts_with(b"/*") && v.ends_with(b"*/") && v.len() >= 4
}

/// Nothing but stars, slashes and space is left.
pub fn is_empty_comment(v: &[u8]) -> bool {
    v.iter()
        .all(|&c| is_space(c) || matches!(c, b'*' | b'/' | 0x0b))
}

/// AbstractDocBlockFixer::isCandidate, which leaves files with "callable $a)" alone.
fn is_candidate(s: &Stream) -> bool {
    let mut has_function_or_variable = false;
    for i in 0..s.len() {
        if s.is_keyword(Some(i), b"callable") && i + 3 < s.len() && s.at(i + 3).value == b")" {
            return false;
        }
        has_function_or_variable |=
            s.kind(i) == Kind::Variable || s.is_keyword(Some(i), b"function");
    }
    has_function_or_variable
}

pub fn is_word(c: u8) -> bool {
    c == b'_' || c.is_ascii_alphanumeric()
}

/// No word goes on at i.
pub fn ends_word(v: &[u8], i: usize) -> bool {
    !v.get(i).is_some_and(|&c| is_word(c))
}

pub fn skip(v: &[u8], i: usize, accepts: impl Fn(u8) -> bool) -> usize {
    i + v
        .get(i..)
        .unwrap_or_default()
        .iter()
        .take_while(|&&c| accepts(c))
        .count()
}

/// End of the space at i, which is at least one character.
pub fn skip_space(v: &[u8], i: usize) -> Option<usize> {
    Some(skip(v, i, is_space)).filter(|&end| end > i)
}

/// End of the "$name" at i.
pub fn variable_end(v: &[u8], i: usize) -> Option<usize> {
    if v.get(i) != Some(&b'$') {
        return None;
    }
    Some(skip(v, i + 1, is_word)).filter(|&end| end > i + 1)
}

pub fn find(v: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    let at = v
        .get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)?;
    Some(from + at)
}

/// End of the tag at i, which can have the prefix "psalm-" or "phpstan-".
fn tag_end(v: &[u8], i: usize, names: &[&[u8]]) -> Option<usize> {
    let tag = v[i..].strip_prefix(b"@")?;
    let name = [&b"psalm-"[..], b"phpstan-"]
        .iter()
        .find_map(|prefix| tag.strip_prefix(*prefix))
        .unwrap_or(tag);
    let found = names.iter().find(|found| name.starts_with(found))?;
    Some(v.len() - name.len() + found.len())
}

/// Start and end of the first tag with one of the names. Text can follow the
/// name directly.
pub fn find_tag(v: &[u8], from: usize, names: &[&[u8]]) -> Option<(usize, usize)> {
    (from..v.len()).find_map(|i| Some((i, tag_end(v, i, names)?)))
}

/// Drops the variable of "@tag Type $name", and calls replace for what to write
/// in place of the type, if not the type itself.
pub fn drop_variable(line: &[u8], tag: &[u8], replacement: Option<&[u8]>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut done = 0;
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[tag]) {
        from = start + 1;
        let Some((type_end, _, end)) = tagged_variable(line, tag_end) else {
            continue;
        };
        match replacement {
            Some(v) => {
                out.extend_from_slice(&line[done..tag_end]);
                out.extend_from_slice(v);
            }
            None => out.extend_from_slice(&line[done..type_end]),
        }
        done = end;
        from = end;
    }
    out.extend_from_slice(&line[done..]);
    (done > 0).then_some(out)
}

/// The " Type $name" after the tag: end of the type, and where the variable is.
pub fn tagged_variable(line: &[u8], tag_end: usize) -> Option<(usize, usize, usize)> {
    let space = skip_space(line, tag_end)?;
    if let Some(end) = variable_end(line, space) {
        return Some((tag_end, space, end));
    }
    let is_type = |c: u8| matches!(c, b'|' | b'\\') || is_word(c);
    let type_end = Some(skip(line, space, is_type)).filter(|&end| end > space)?;
    let name = skip_space(line, type_end)?;
    Some((type_end, name, variable_end(line, name)?))
}

/// "/* @var" -> "/** @var"
pub fn open_doc_comment(v: &[u8]) -> Option<Vec<u8>> {
    let tag = skip_space(v, 2).filter(|_| v.starts_with(b"/*"))?;
    tag_end(v, tag, &[b"var"])?;
    Some([b"/**", &v[2..]].concat())
}

/// The name of the first function with a name after i.
pub fn function_name_after(s: &Stream, i: usize) -> Option<&[u8]> {
    (i + 1..s.len())
        .filter(|&j| s.is_keyword(Some(j), b"function"))
        .filter_map(|j| s.next_meaningful(j))
        .find(|&name| s.kind(name) == Kind::Ident)
        .map(|name| s.at(name).value.as_slice())
}
