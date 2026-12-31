//! Rewrites type names inside the types of phpdoc tags.

use crate::docblock::DocLine;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Annotation::TAGS_WITH_TYPES, without the type aliases PHP-CS-Fixer keeps.
const TYPED_TAGS: &[&[u8]] = &[
    b"@extends",
    b"@implements",
    b"@method",
    b"@param",
    b"@param-out",
    b"@phpstan-import-type",
    b"@phpstan-var",
    b"@property",
    b"@property-read",
    b"@property-write",
    b"@psalm-import-type",
    b"@psalm-var",
    b"@return",
    b"@throws",
    b"@type",
    b"@var",
];

/// Replaces each type name that rename gives a new name for.
pub fn rename_types(s: &mut Stream, rename: impl Fn(&[u8]) -> Option<Vec<u8>>) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        if s.kind(i) == Kind::DocComment
            && let Some(v) = edit_doc_lines(&s.at(i).value, |line| rename_in_line(line, &rename))
        {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

/// The doc comment with lines that edit changed, also the ones of its "/**" and
/// "*/". None without any, or when a line lacks the "*".
pub fn edit_doc_lines(v: &[u8], edit: impl Fn(&mut DocLine) -> bool) -> Option<Vec<u8>> {
    let text = v.strip_prefix(b"/**")?.strip_suffix(b"*/")?;
    let count = text.split(|&c| c == b'\n').count();
    let mut lines = Vec::with_capacity(count);
    let mut changed = false;
    for (n, line) in text.split(|&c| c == b'\n').enumerate() {
        let star = if n == 0 {
            0
        } else {
            match line.iter().position(|&c| c == b'*') {
                Some(star) => star + 1,
                // only the "*/" is on the last line
                None if n + 1 == count && line.trim_ascii().is_empty() => line.len(),
                None => return None,
            }
        };
        let blanks = line[star..].iter().take_while(|&&c| is_blank(c)).count();
        let start = star + if n == 0 { blanks } else { blanks.min(1) };
        let (prefix, content) = line.split_at(start);
        let mut line = DocLine::new(content);
        changed |= edit(&mut line);
        lines.push([prefix, &line.content].concat());
    }
    changed.then(|| [b"/**", lines.join(&b'\n').as_slice(), b"*/"].concat())
}

fn rename_in_line(line: &mut DocLine, rename: &impl Fn(&[u8]) -> Option<Vec<u8>>) -> bool {
    let Some((tag, start)) = line.tag() else {
        return false;
    };
    if !TYPED_TAGS.iter().any(|name| **name == *tag) {
        return false;
    }
    let end = start + type_len(&line.content[start..]);
    let ty = &line.content[start..end];
    let new = rename_names(ty, rename);
    if new == ty {
        return false;
    }
    line.content.splice(start..end, new);
    true
}

fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t')
}

/// Index after the quoted literal that starts at i.
fn skip_quoted(v: &[u8], i: usize) -> usize {
    v[i + 1..]
        .iter()
        .position(|&c| c == v[i])
        .map_or(v.len(), |len| i + len + 2)
}

/// Length of the type v starts with. Spaces inside brackets, around "|" and "&"
/// and after the ":" of a callable are part of it.
fn type_len(v: &[u8]) -> usize {
    let mut depth = 0;
    let mut i = 0;
    while i < v.len() {
        match v[i] {
            b'\'' | b'"' => {
                i = skip_quoted(v, i);
                continue;
            }
            b'<' | b'{' | b'(' | b'[' => depth += 1,
            b'>' | b'}' | b')' | b']' if depth == 0 => return i,
            b'>' | b'}' | b')' | b']' => depth -= 1,
            c if is_blank(c) && depth == 0 => {
                let next = i + v[i..].iter().take_while(|&&c| is_blank(c)).count();
                let before = i.checked_sub(1).map(|p| v[p]);
                let joins = matches!(v.get(next), Some(b'|' | b'&'))
                    || matches!(before, Some(b'|' | b'&' | b':' | b'?'))
                    || (v.get(next) == Some(&b':') && before == Some(b')'));
                if !joins {
                    return i;
                }
                i = next;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    v.len()
}

/// Length of the type name v starts with; "-" joins words: "non-empty-string".
fn name_len(v: &[u8]) -> usize {
    let is_word = |c: &u8| *c == b'_' || c.is_ascii_alphanumeric();
    if !v
        .first()
        .is_some_and(|&c| matches!(c, b'$' | b'_' | b'\\') || c.is_ascii_alphabetic())
    {
        return 0;
    }
    let mut len = 1;
    while let Some(c) = v.get(len) {
        if is_word(c) || *c == b'\\' {
            len += 1;
        } else if *c == b'-' && v.get(len + 1).is_some_and(is_word) {
            len += 2;
        } else {
            break;
        }
    }
    len
}

/// TypeExpression::mapTypes. Quoted literals, array shape keys, class constants
/// and namespaced names stay.
fn rename_names(ty: &[u8], rename: &impl Fn(&[u8]) -> Option<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::with_capacity(ty.len());
    let mut brackets = Vec::new();
    let mut i = 0;
    while i < ty.len() {
        match ty[i] {
            b'\'' | b'"' => {
                let end = skip_quoted(ty, i);
                out.extend_from_slice(&ty[i..end]);
                i = end;
                continue;
            }
            c @ (b'<' | b'{' | b'(' | b'[') => brackets.push(c),
            b'>' | b'}' | b')' | b']' => {
                brackets.pop();
            }
            _ => {}
        }
        let len = name_len(&ty[i..]);
        if len == 0 {
            out.push(ty[i]);
            i += 1;
            continue;
        }
        let name = &ty[i..i + len];
        let after = &ty[i + len..];
        let after = &after[after
            .iter()
            .take_while(|&&c| is_blank(c) || c == b'?')
            .count()..];
        let is_other = name.contains(&b'\\')
            || (i > 0 && matches!(ty[i - 1], b':' | b'\\'))
            || after.starts_with(b"::")
            || (brackets.last() == Some(&b'{') && after.starts_with(b":"));
        match rename(name).filter(|_| !is_other) {
            Some(new) => out.extend_from_slice(&new),
            None => out.extend_from_slice(name),
        }
        i += len;
    }
    out
}

impl DocLine {
    /// The tag the line starts with, and where the text after it starts.
    pub fn tag(&self) -> Option<(&[u8], usize)> {
        let v = &self.content;
        let count = |from: usize, accepts: fn(u8) -> bool| {
            v[from..].iter().take_while(|&&c| accepts(c)).count()
        };
        let start = count(0, |c| c == b' ');
        let end = start + count(start, |c| !is_space(c));
        let text = end + count(end, is_space);
        (v.get(start) == Some(&b'@') && text > end).then(|| (&v[start..end], text))
    }
}
