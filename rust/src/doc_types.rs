//! The types in the annotations of a doc comment, like PHP-CS-Fixer's
//! DocBlock\Annotation reads them.

use crate::text::{char_at, is_hspace, is_pcre_space, skip_chars};
use crate::type_expression::{identifier, skip_hspace, type_ends};

/// Annotation::TAGS_WITH_TYPES
pub const TYPED_TAGS: &[&[u8]] = &[
    b"extends",
    b"implements",
    b"method",
    b"param",
    b"param-out",
    b"phpstan-import-type",
    b"phpstan-type",
    b"phpstan-var",
    b"property",
    b"property-read",
    b"property-write",
    b"psalm-import-type",
    b"psalm-type",
    b"psalm-var",
    b"return",
    b"throws",
    b"type",
    b"var",
];

/// Tag::getName: the first "@name" that space or the end follows.
pub fn tag_of(line: &[u8]) -> &[u8] {
    let is_name = |c: &&u8| matches!(c, b'_' | b'-') || c.is_ascii_alphanumeric();
    let ats = line.iter().enumerate().filter(|&(_, &c)| c == b'@');
    ats.map(|(at, _)| {
        let len = line[at + 1..].iter().take_while(is_name).count();
        (at + 1, at + 1 + len)
    })
    .find(|&(start, end)| end > start && char_at(line, end).is_none_or(is_pcre_space))
    .map_or(b"other", |(start, end)| &line[start..end])
}

/// Annotation::getTypesContent: start and end of the types after the tag.
pub fn types_range(annotation: &[u8], tag: &[u8]) -> Option<(usize, usize)> {
    let star = skip_hspace(annotation, 0);
    let start = if annotation.get(star) == Some(&b'*') {
        star + 1
    } else if annotation.starts_with(b"/**") {
        3
    } else {
        return None;
    };
    let at = skip_chars(annotation, start, |c| c == '*' || is_hspace(c));
    let tag_end = at + 1 + tag.len();
    if annotation.get(at) != Some(&b'@')
        || !annotation.get(at + 1..tag_end)?.eq_ignore_ascii_case(tag)
    {
        return None;
    }
    let start = skip_hspace(annotation, tag_end);
    if start == tag_end {
        return None;
    }
    let is_end = |c: Option<char>| c.is_some_and(|c| matches!(c, '.' | '$') || is_pcre_space(c));
    let end = type_ends(annotation, start).into_iter().find(|&end| {
        let next = char_at(annotation, end);
        next.is_none_or(|c| c == '*')
            || is_end(next)
            || (next == Some('&') && is_end(char_at(annotation, end + 1)))
    })?;
    Some((start, end))
}

/// End of the class name at i, which can be qualified.
pub fn class_name_end(v: &[u8], i: usize) -> Option<usize> {
    let mut end = identifier(v, i + usize::from(v.get(i) == Some(&b'\\')))?;
    while v.get(end) == Some(&b'\\')
        && let Some(next) = identifier(v, end + 1)
    {
        end = next;
    }
    Some(end)
}

pub fn is_class_name(v: &[u8]) -> bool {
    class_name_end(v, 0) == Some(v.len())
}
