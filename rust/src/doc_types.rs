//! The types in the annotations of a doc comment, like PHP-CS-Fixer's
//! DocBlock\Annotation reads them.

use std::sync::LazyLock;

use regex::bytes::{Captures, Regex};

use crate::stream::Stream;
use crate::text::{char_at, is_hspace, is_pcre_space, skip_chars};
use crate::token::Kind;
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

/// A pattern run like PHP-CS-Fixer's Preg does: in UTF-8 mode, or byte by byte
/// when the text is no valid UTF-8. Knows PCRE's "\h" and "\R".
pub struct Preg {
    utf8: Regex,
    bytes: Regex,
}

impl Preg {
    pub fn new(pattern: &str) -> Self {
        let utf8 = pattern
            .replace(r"\s", r"[\s\x{180e}]")
            .replace(
                r"\h",
                r"[\t\x20\xa0\x{1680}\x{180e}\x{2000}-\x{200a}\x{202f}\x{205f}\x{3000}]",
            )
            .replace(r"\R", r"(?:\r\n|[\n\x0b\x0c\r\x{85}\x{2028}\x{2029}])");
        let bytes = pattern
            .replace(r"\h", r"[\t\x20\xa0]")
            .replace(r"\R", r"(?:\r\n|[\n\x0b\x0c\r\x85])");
        Self {
            utf8: Regex::new(&utf8).unwrap(),
            bytes: Regex::new(&format!("(?-u){bytes}")).unwrap(),
        }
    }

    fn regex(&self, v: &[u8]) -> &Regex {
        if std::str::from_utf8(v).is_ok() {
            &self.utf8
        } else {
            &self.bytes
        }
    }

    pub fn is_match(&self, v: &[u8]) -> bool {
        self.regex(v).is_match(v)
    }

    pub fn captures<'a>(&self, v: &'a [u8]) -> Option<Captures<'a>> {
        self.regex(v).captures(v)
    }

    /// Where the match ends, 0 without one.
    pub fn end(&self, v: &[u8]) -> usize {
        self.regex(v).find(v).map_or(0, |found| found.end())
    }
}

/// A line that starts with a tag: " * @phpstan-param ...".
pub struct TagLine {
    /// Lowercase, without "phpstan-" or "psalm-".
    pub name: Vec<u8>,
    pub is_prefixed: bool,
    /// Where the text after the tag starts.
    pub rest: usize,
}

pub fn tag_line(line: &[u8]) -> Option<TagLine> {
    static TAG: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)^\h*(?:/\*\*|\*)\h*@([a-z][a-z-]*)\h+"));
    let found = TAG.captures(line)?;
    let tag = found[1].to_ascii_lowercase();
    let name = without_tool_prefix(&tag);
    Some(TagLine {
        name: name.to_vec(),
        is_prefixed: name.len() < tag.len(),
        rest: found[0].len(),
    })
}

/// "param" for "phpstan-param" and "psalm-param".
pub fn without_tool_prefix(tag: &[u8]) -> &[u8] {
    tag.strip_prefix(b"phpstan-")
        .or_else(|| tag.strip_prefix(b"psalm-"))
        .unwrap_or(tag)
}

/// Where the type starts in the text after such a tag, behind "Alias =" or "static".
pub fn type_offset(name: &[u8], is_prefixed: bool, rest: &[u8]) -> usize {
    static ALIAS: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)^[a-z_\x80-\xff][a-z0-9_\x80-\xff]*\h*(?:=\h*)?"));
    static STATIC: LazyLock<Preg> = LazyLock::new(|| Preg::new(r"(?i)^static\h+"));
    match name {
        b"type" | b"import-type" if is_prefixed => ALIAS.end(rest),
        b"method" => STATIC.end(rest),
        _ => 0,
    }
}

/// Where the type starts in a line with a tag that has one.
pub fn line_type_start(line: &[u8]) -> Option<usize> {
    let tag = tag_line(line)?;
    let is_typed = match tag.name.as_slice() {
        b"import-type" => tag.is_prefixed,
        b"extends" | b"implements" | b"method" | b"param" | b"param-out" | b"property"
        | b"property-read" | b"property-write" | b"return" | b"throws" | b"type" | b"var" => true,
        _ => false,
    };
    is_typed.then(|| tag.rest + type_offset(&tag.name, tag.is_prefixed, &line[tag.rest..]))
}

/// The bracket that c closes.
pub fn opening_of(c: u8) -> Option<u8> {
    match c {
        b')' => Some(b'('),
        b'>' => Some(b'<'),
        b'}' => Some(b'{'),
        _ => None,
    }
}

/// The closing quote of the quote at open.
pub fn quote_end(v: &[u8], open: usize) -> Option<usize> {
    let mut i = open + 1;
    while let Some(&c) = v.get(i) {
        if c == v[open] {
            return Some(i);
        }
        i += 1 + usize::from(c == b'\\');
    }
    None
}

/// The space at i ends the type that v starts with: no "|", "&" or ":" is next to it.
pub fn is_type_end(v: &[u8], i: usize) -> bool {
    // the first bytes of what "\h" matches
    if !matches!(v[i], b'\t' | b' ' | 0xa0 | 0xc2 | 0xe1..=0xe3) {
        return false;
    }
    let is_byte_space = |c: &u8| matches!(c, b'\t' | b' ' | 0xa0);
    let goes_on = |c: Option<&u8>| matches!(c, Some(b'|' | b'&' | b':'));
    let rest = &v[i..];
    let after = match std::str::from_utf8(rest) {
        Ok(text) => text.trim_start_matches(is_hspace).as_bytes(),
        Err(_) => &rest[rest.iter().take_while(|c| is_byte_space(c)).count()..],
    };
    if after.len() == rest.len() || goes_on(after.first()) {
        return false;
    }
    let before = match std::str::from_utf8(&v[..i]) {
        Ok(text) => text.trim_end_matches(is_hspace).as_bytes().last(),
        Err(_) => v[..i].iter().rfind(|c| !is_byte_space(c)),
    };
    !goes_on(before)
}

/// Length of the type v starts with, which goes on in the next lines while a
/// bracket is open. None when its brackets do not match.
pub fn type_length(v: &[u8]) -> Option<usize> {
    let mut open = Vec::new();
    let mut i = 0;
    while let Some(&c) = v.get(i) {
        match c {
            b'\'' | b'"' => i = quote_end(v, i)?,
            b'(' | b'<' | b'{' => open.push(c),
            b')' | b'>' | b'}' if open.pop() != opening_of(c) => return None,
            b')' | b'>' | b'}' => {}
            b'*' if v.get(i + 1) == Some(&b'/') => return open.is_empty().then_some(i),
            _ if !open.is_empty() => {}
            b'\r' | b'\n' => return Some(i),
            _ if is_type_end(v, i) => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The bracket that closes the one at open, in a type whose brackets match.
pub fn closing_bracket(v: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut i = open;
    while let Some(&c) = v.get(i) {
        match c {
            b'\'' | b'"' => i = quote_end(v, i)?,
            b'(' | b'<' | b'{' => depth += 1,
            b')' | b'>' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The parts between the commas that are in no bracket.
pub fn split_at_commas(v: &[u8]) -> Vec<&[u8]> {
    let mut parts = Vec::new();
    let (mut depth, mut start, mut i) = (0, 0, 0);
    while let Some(&c) = v.get(i) {
        match c {
            b'\'' | b'"' => i = quote_end(v, i).unwrap_or(v.len()),
            b'(' | b'<' | b'{' => depth += 1,
            b')' | b'>' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                parts.push(&v[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(&v[start..]);
    parts
}

/// "array", "list" or "object" when v, the text before a "{", ends with one.
pub fn shape_name(v: &[u8]) -> Option<Vec<u8>> {
    static SHAPE: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)(?:^|[^\w\\-])(?:non-empty-)?(array|list|object)\h*\n?$"));
    SHAPE.captures(v).map(|found| found[1].to_ascii_lowercase())
}

/// A line inside a doc comment: "{prefix}{space}{content}{line break}".
pub struct InnerLine<'a> {
    /// Up to the "*".
    pub prefix: &'a [u8],
    pub content: &'a [u8],
    pub line_break: &'a [u8],
}

/// None for the line that ends the doc comment and one without "*".
pub fn inner_line(line: &[u8]) -> Option<InnerLine<'_>> {
    static LINE: LazyLock<Preg> = LazyLock::new(|| Preg::new(r"(?s)^(\h*\*)\h*(.*?)(\R?)$"));
    let found = LINE.captures(line)?;
    let part = |n| found.get(n).map_or(&b""[..], |part| part.as_bytes());
    let prefix = part(1);
    (line.get(prefix.len()) != Some(&b'/')).then(|| InnerLine {
        prefix,
        content: part(2),
        line_break: part(3),
    })
}

/// The lines, each with its "\n".
pub fn lines_of(v: &[u8]) -> Vec<&[u8]> {
    v.split_inclusive(|&c| c == b'\n').collect()
}

/// What trim() strips: TrimCharacters::DEFAULT.
pub fn is_trimmed(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0b | 0x0c)
}

/// Replaces each doc comment for which edit returns other text.
pub fn edit_doc_comments(s: &mut Stream, edit: impl Fn(&[u8]) -> Vec<u8>) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        if s.kind(i) != Kind::DocComment {
            continue;
        }
        let v = edit(&s.at(i).value);
        if v != *s.at(i).value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}
