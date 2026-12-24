//! Doctrine annotations in doc comments, a port of PHP-CS-Fixer's
//! Doctrine\Annotation tokens.

use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    /// Space, and text outside annotations.
    None,
    Number,
    String,
    Identifier,
    At,
    CloseCurly,
    CloseParen,
    Comma,
    Equals,
    NamespaceSeparator,
    OpenCurly,
    OpenParen,
    Colon,
    Minus,
}

pub struct Token {
    pub kind: Type,
    pub content: Vec<u8>,
}

impl Token {
    fn new(kind: Type, content: &[u8]) -> Self {
        Token {
            kind,
            content: content.to_vec(),
        }
    }

    pub fn space(content: &[u8]) -> Self {
        Self::new(Type::None, content)
    }

    /// Space, with the "*" of new lines. Text like "%" has the type None too.
    pub fn is_space(&self) -> bool {
        self.kind == Type::None && self.content.iter().all(|&c| is_space(c) || c == b'*')
    }

    pub fn has_newline(&self) -> bool {
        self.content.contains(&b'\n')
    }
}

/// Tags that are no Doctrine annotations.
const IGNORED_TAGS: &[&str] = &[
    "abstract",
    "access",
    "code",
    "deprec",
    "encode",
    "exception",
    "final",
    "ingroup",
    "inheritdoc",
    "inheritDoc",
    "magic",
    "name",
    "toc",
    "tutorial",
    "private",
    "static",
    "staticvar",
    "staticVar",
    "throw",
    "api",
    "author",
    "category",
    "copyright",
    "deprecated",
    "example",
    "filesource",
    "global",
    "ignore",
    "internal",
    "license",
    "link",
    "method",
    "package",
    "param",
    "property",
    "property-read",
    "property-write",
    "return",
    "see",
    "since",
    "source",
    "subpackage",
    "throws",
    "todo",
    "TODO",
    "usedBy",
    "uses",
    "var",
    "version",
    "after",
    "afterClass",
    "backupGlobals",
    "backupStaticAttributes",
    "before",
    "beforeClass",
    "codeCoverageIgnore",
    "codeCoverageIgnoreStart",
    "codeCoverageIgnoreEnd",
    "covers",
    "coversDefaultClass",
    "coversNothing",
    "dataProvider",
    "depends",
    "expectedException",
    "expectedExceptionCode",
    "expectedExceptionMessage",
    "expectedExceptionMessageRegExp",
    "group",
    "large",
    "medium",
    "preserveGlobalState",
    "requires",
    "runTestsInSeparateProcesses",
    "runInSeparateProcess",
    "small",
    "test",
    "testdox",
    "ticket",
    "SuppressWarnings",
    "noinspection",
    "package_version",
    "enduml",
    "startuml",
    "psalm",
    "phpstan",
    "template",
    "fix",
    "FIXME",
    "fixme",
    "override",
];

/// Runs edit over the annotations of each doc comment of a class or a member.
pub fn edit_annotations(s: &mut Stream, edit: impl Fn(&mut Vec<Token>)) -> bool {
    edit_annotations_ignoring(s, None, edit)
}

/// The ignored_tags option, None when it is not given as a list of strings.
pub fn ignored_tags_option(options: &Value) -> Option<Vec<Vec<u8>>> {
    let tags = options.get("ignored_tags")?.as_strings()?;
    Some(
        tags.into_iter()
            .map(|tag| tag.as_bytes().to_vec())
            .collect(),
    )
}

/// edit_annotations with the configured tags that are no annotations, in place
/// of the default ones.
pub fn edit_annotations_ignoring(
    s: &mut Stream,
    ignored_tags: Option<&[Vec<u8>]>,
    edit: impl Fn(&mut Vec<Token>),
) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        if s.kind(i) != Kind::DocComment {
            continue;
        }
        // the edits only touch annotations, so a comment without one stays as
        // is, and the owner check, which scans back to the class, is skipped
        let Some(mut tokens) = parse(&s.at(i).value, ignored_tags) else {
            continue;
        };
        if !tokens.iter().any(|t| t.kind == Type::At) || !documents_class_or_member(s, i) {
            continue;
        }
        edit(&mut tokens);
        let v: Vec<u8> = tokens.into_iter().flat_map(|t| t.content).collect();
        if v != s.at(i).value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// The next token from i on, with its start and end.
fn scan(v: &[u8], mut i: usize) -> Option<(Type, usize, usize)> {
    while let Some(&c) = v.get(i) {
        if is_space(c) || c == b'*' {
            i += 1;
            continue;
        }
        if let Some(len) = identifier_len(&v[i..]) {
            return Some((Type::Identifier, i, i + len));
        }
        if let Some(len) = number_len(&v[i..]) {
            return Some((Type::Number, i, i + len));
        }
        if let Some(len) = string_len(&v[i..]) {
            return Some((Type::String, i, i + len));
        }
        let kind = match c {
            b'@' => Type::At,
            b',' => Type::Comma,
            b'(' => Type::OpenParen,
            b')' => Type::CloseParen,
            b'{' => Type::OpenCurly,
            b'}' => Type::CloseCurly,
            b'=' => Type::Equals,
            b':' => Type::Colon,
            b'-' => Type::Minus,
            b'\\' => Type::NamespaceSeparator,
            b'_' | b'a'..=b'z' | b'A'..=b'Z' => Type::Identifier,
            // a string that does not end
            b'"' => Type::String,
            _ => Type::None,
        };
        return Some((kind, i, i + 1));
    }
    None
}

/// [a-z_\\][a-z0-9_:\\]*[a-z_][a-z0-9_]*
fn identifier_len(v: &[u8]) -> Option<usize> {
    let is_letter = |c: u8| c == b'_' || c.is_ascii_alphabetic();
    if !v.first().is_some_and(|&c| is_letter(c) || c == b'\\') {
        return None;
    }
    let len = v
        .iter()
        .take_while(|&&c| matches!(c, b':' | b'\\' | b'_') || c.is_ascii_alphanumeric())
        .count();
    let last_letter = v[..len].iter().rposition(|&c| is_letter(c))?;
    if last_letter == 0 {
        return None;
    }
    let tail = v[last_letter..len].iter();
    Some(last_letter + tail.take_while(|&&c| !matches!(c, b':' | b'\\')).count())
}

/// [+-]?[0-9]+(?:\.[0-9]+)*(?:e[+-]?[0-9]+)?
fn number_len(v: &[u8]) -> Option<usize> {
    let digits = |from: usize| {
        let rest = v.get(from..).unwrap_or_default();
        let len = rest.iter().take_while(|c| c.is_ascii_digit()).count();
        (len > 0).then_some(from + len)
    };
    let sign = |from: usize| from + usize::from(matches!(v.get(from), Some(b'+' | b'-')));
    let mut end = digits(sign(0))?;
    while v.get(end) == Some(&b'.')
        && let Some(next) = digits(end + 1)
    {
        end = next;
    }
    if matches!(v.get(end), Some(b'e' | b'E'))
        && let Some(next) = digits(sign(end + 1))
    {
        end = next;
    }
    Some(end)
}

/// "(?:""|[^"])*"
fn string_len(v: &[u8]) -> Option<usize> {
    if v.first() != Some(&b'"') {
        return None;
    }
    let mut end = None;
    let mut i = 1;
    while let Some(quote) = v.get(i..)?.iter().position(|&c| c == b'"') {
        end = Some(i + quote + 1);
        if v.get(i + quote + 1) != Some(&b'"') {
            break;
        }
        i += quote + 2;
    }
    end
}

/// None when a string does not end, which Doctrine would change.
fn parse(v: &[u8], ignored_tags: Option<&[Vec<u8>]>) -> Option<Vec<Token>> {
    let is_ignored = |name: &[u8]| match ignored_tags {
        Some(tags) => tags.iter().any(|t| t == name),
        None => IGNORED_TAGS.iter().any(|t| t.as_bytes() == name),
    };
    let mut tokens = Vec::new();
    let mut text_start = 0;
    let mut i = 0;
    while let Some(at) = v[i..].iter().position(|&c| c == b'@').map(|p| i + p) {
        i = at + 1;
        if at > 0 && !is_space(v[at - 1]) {
            continue;
        }
        let mut spans: Vec<(Type, usize, usize)> = Vec::new();
        let mut count = 0;
        let mut depth = 0;
        let mut end = at;
        while let Some(token) = scan(v, end) {
            let kind = token.0;
            let is_annotation = match spans.len() {
                0 => kind == Type::At,
                1 => {
                    let name = &v[token.1..token.2];
                    kind == Type::Identifier && !is_ignored(name)
                }
                _ => depth > 0 || matches!(kind, Type::None | Type::OpenParen),
            };
            if !is_annotation {
                break;
            }
            end = token.2;
            spans.push(token);
            if spans.len() == 2 {
                count = 2;
            }
            if kind == Type::OpenParen {
                depth += 1;
            } else if kind == Type::CloseParen {
                depth -= 1;
                if depth == 0 {
                    count = spans.len();
                    break;
                }
            }
        }
        if depth != 0 {
            break;
        }
        for &(kind, start, end) in &spans[..count] {
            if kind == Type::String && end - start == 1 {
                return None;
            }
            if start > text_start {
                tokens.push(Token::space(&v[text_start..start]));
            }
            tokens.push(Token::new(kind, &v[start..end]));
            text_start = end;
            i = end;
        }
    }
    if text_start < v.len() {
        tokens.push(Token::space(&v[text_start..]));
    }
    Some(tokens)
}

/// Index of the last token of the annotation at i; None when it has no end.
pub fn annotation_end(tokens: &[Token], i: usize) -> Option<usize> {
    let kind = |j: usize| tokens.get(j).map(|t| t.kind);
    let open = if kind(i + 2) == Some(Type::OpenParen) {
        i + 2
    } else if kind(i + 2) == Some(Type::None)
        && kind(i + 3) == Some(Type::OpenParen)
        && is_annotation_gap(&tokens[i + 2].content)
    {
        i + 3
    } else {
        return Some(i + 1);
    };
    let mut depth = 0;
    for (j, t) in tokens.iter().enumerate().skip(open) {
        match t.kind {
            Type::OpenParen => depth += 1,
            Type::CloseParen => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(j);
        }
    }
    None
}

/// Only space, and a "*" at the start of lines: ^(\r?\n\s*\*\s*)*\s*$
fn is_annotation_gap(v: &[u8]) -> bool {
    let mut may_star = false;
    for &c in v {
        match c {
            b'\n' => may_star = true,
            b'*' if may_star => may_star = false,
            _ if is_space(c) => {}
            _ => return false,
        }
    }
    true
}

pub fn next_meaningful(tokens: &[Token], i: usize) -> Option<usize> {
    (i + 1..tokens.len()).find(|&j| tokens[j].kind != Type::None)
}

fn documents_class_or_member(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    while let Some(j) =
        next.filter(|_| s.is_any_keyword(next, &[b"abstract", b"final", b"readonly"]))
    {
        next = s.next_meaningful(j);
    }
    if s.is_keyword(next, b"class") {
        return true;
    }
    while let Some(j) = next {
        let is_visibility = s.is_any_keyword(next, &[b"public", b"protected", b"private"]);
        let is_modifier = is_visibility
            || s.is_any_keyword(
                next,
                &[
                    b"final",
                    b"abstract",
                    b"readonly",
                    b"public(set)",
                    b"protected(set)",
                    b"private(set)",
                ],
            )
            || s.kind(j) == Kind::Ident
            || s.is_any_punct(next, &[b"\\", b"?"]);
        // PHP-CS-Fixer skips promoted properties with a visibility
        if !is_modifier || (is_visibility && is_constructor_parameter(s, j)) {
            return is_member(s, j);
        }
        next = s.next_meaningful(j);
    }
    false
}

fn is_constructor_parameter(s: &Stream, i: usize) -> bool {
    let name = s
        .enclosing_parameter_list(i)
        .and_then(|open| s.prev_meaningful(open));
    name.is_some_and(|n| s.at(n).value.eq_ignore_ascii_case(b"__construct"))
}

/// The token at i is the keyword or variable of a class member.
fn is_member(s: &Stream, i: usize) -> bool {
    let Some(open) = enclosing_brace(s, i) else {
        return false;
    };
    if !s
        .brace_owner(open)
        .is_some_and(|owner| s.is_keyword(Some(owner), b"class"))
    {
        return false;
    }
    if s.is_keyword(Some(i), b"function") {
        return !s.is_punct(s.next_meaningful(i), b"(");
    }
    if s.kind(i) != Kind::Variable {
        return s.is_any_keyword(Some(i), &[b"const", b"use", b"case"]);
    }
    let mut depth = 0;
    for j in (open + 1..i).rev() {
        if s.is_punct(Some(j), b")") {
            depth += 1;
        } else if s.is_punct(Some(j), b"(") {
            if depth == 0 {
                return is_promoted(s, j, i);
            }
            depth -= 1;
        }
    }
    true
}

fn is_promoted(s: &Stream, open: usize, variable: usize) -> bool {
    let Some(name) = s
        .prev_meaningful(open)
        .filter(|&name| s.at(name).value == b"__construct")
    else {
        return false;
    };
    s.is_keyword(s.prev_meaningful(name), b"function")
        && (open + 1..variable)
            .rev()
            .take_while(|&j| s.kind(j) != Kind::Variable)
            .any(|j| {
                s.is_keyword(Some(j), b"final")
                    || (s.is_property_modifier(j)
                        && !s.is_any_keyword(Some(j), &[b"static", b"var"]))
            })
}

/// The "{" that i is directly in.
fn enclosing_brace(s: &Stream, i: usize) -> Option<usize> {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth == 0 {
                return Some(j);
            }
            depth -= 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_byte() {
        let v = b"/**\n * @Foo(a=\"b \"\"c\"\"\", {1.5, -2}) text\n * @var int\n * @A\\B::C\n */";
        let tokens = parse(v, None).unwrap();
        let joined: Vec<u8> = tokens.iter().flat_map(|t| t.content.clone()).collect();
        assert_eq!(joined, v);
        let kinds = |kind| tokens.iter().filter(|t| t.kind == kind).count();
        assert_eq!(
            (kinds(Type::At), kinds(Type::String), kinds(Type::Number)),
            (2, 1, 2)
        );
        assert!(parse(b"/** @Foo(a=\" ) */", None).is_none());
    }
}
