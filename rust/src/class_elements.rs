//! The elements of a class body with everything around them, so that they can
//! change places.

use crate::stream::Stream;
use crate::token::{Kind, Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementKind {
    TraitImport,
    Case,
    Const,
    Property,
    Construct,
    Destruct,
    Magic,
    /// setUp(), tearDown(), ...
    PhpUnit,
    Method,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Visibility {
    Public,
    Protected,
    Private,
}

/// Tokens start..=end: space and comments before an element belong to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub start: usize,
    pub end: usize,
    pub kind: ElementKind,
    pub visibility: Visibility,
    pub name: Vec<u8>,
}

/// PHPUnit's own methods, in the order they run.
pub const PHPUNIT_METHODS: &[&[u8]] = &[
    b"setupbeforeclass",
    b"dosetupbeforeclass",
    b"teardownafterclass",
    b"doteardownafterclass",
    b"setup",
    b"dosetup",
    b"assertpreconditions",
    b"assertpostconditions",
    b"teardown",
    b"doteardown",
];

/// The elements of the body opened at open.
pub fn elements(s: &Stream, open: usize) -> Vec<Element> {
    let mut out = Vec::new();
    let mut start = open + 1;
    while let Some(element) = next_element(s, start) {
        start = element.end + 1;
        out.push(element);
    }
    out
}

fn next_element(s: &Stream, start: usize) -> Option<Element> {
    let mut visibility = Visibility::Public;
    let mut i = start;
    while i < s.len() {
        let at = Some(i);
        if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i)?;
        } else if s.is_punct(at, b"}") {
            return None;
        } else if s.is_keyword(at, b"protected") {
            visibility = Visibility::Protected;
        } else if s.is_keyword(at, b"private") {
            visibility = Visibility::Private;
        } else if s.kind(i) == Kind::Variable
            || s.is_any_keyword(at, &[b"use", b"case", b"const", b"function"])
        {
            return Some(Element {
                start,
                end: element_end(s, i)?,
                kind: element_kind(s, i),
                visibility,
                name: s
                    .next_meaningful(i)
                    .map(|n| s.at(n).value.to_vec())
                    .unwrap_or_default(),
            });
        }
        i += 1;
    }
    None
}

fn element_kind(s: &Stream, i: usize) -> ElementKind {
    if s.kind(i) == Kind::Variable {
        return ElementKind::Property;
    }
    if s.is_keyword(Some(i), b"use") {
        return ElementKind::TraitImport;
    }
    if s.is_keyword(Some(i), b"case") {
        return ElementKind::Case;
    }
    if s.is_keyword(Some(i), b"const") {
        return ElementKind::Const;
    }
    // PHP-CS-Fixer takes the "&" of "function &__get()" for the name
    let name = s
        .next_meaningful(i)
        .map(|n| s.at(n).value.to_ascii_lowercase())
        .unwrap_or_default();
    match name.as_slice() {
        b"__construct" => ElementKind::Construct,
        b"__destruct" => ElementKind::Destruct,
        _ if PHPUNIT_METHODS.contains(&name.as_slice()) => ElementKind::PhpUnit,
        _ if name.starts_with(b"__") => ElementKind::Magic,
        _ => ElementKind::Method,
    }
}

/// The last token of the element whose keyword or variable is at i, with the
/// comments on the same line.
fn element_end(s: &Stream, i: usize) -> Option<usize> {
    let mut end = s.next_punct(i, &[b"(", b"{", b";"])?;
    if s.is_punct(Some(end), b"(") {
        end = s.next_punct(s.match_forward(end)?, &[b"{", b";"])?;
    }
    if s.is_punct(Some(end), b"{") {
        end = s.match_forward(end)?;
    }
    let mut next = end + 1;
    while next < s.len() && (s.is_inline_space(next) || s.at(next).is_comment()) {
        if s.at(next).is_comment() {
            end = next;
        }
        next += 1;
    }
    Some(end)
}

/// Rewrites the body opened at open with its elements in the sorted order.
pub fn reorder(s: &mut Stream, open: usize, elements: &[Element], sorted: &[Element]) -> bool {
    let Some(last) = elements.last().filter(|_| elements != sorted) else {
        return false;
    };
    let tokens: Vec<Token> = sorted
        .iter()
        .flat_map(|e| s.tokens()[e.start..=e.end].to_vec())
        .collect();
    s.replace_reordered(open + 1, last.end, tokens)
}
