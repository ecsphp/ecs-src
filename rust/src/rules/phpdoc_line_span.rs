use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the docblocks of classes, functions and members on several lines,
/// or as configured per element on one line.
#[derive(Clone, Copy)]
pub struct PhpdocLineSpan {
    /// By element, in the order of ELEMENTS.
    pub spans: [Span; 8],
}

#[derive(Clone, Copy, PartialEq)]
pub enum Span {
    Keep,
    Single,
    Multi,
}

const ELEMENTS: [&str; 8] = [
    "class",
    "trait_import",
    "const",
    "property",
    "method",
    "case",
    "function",
    "other",
];
const CLASS: usize = 0;
const TRAIT_IMPORT: usize = 1;
const CONST: usize = 2;
const PROPERTY: usize = 3;
const METHOD: usize = 4;
const CASE: usize = 5;
const FUNCTION: usize = 6;
const OTHER: usize = 7;

impl Default for PhpdocLineSpan {
    fn default() -> Self {
        let mut spans = [Span::Multi; 8];
        spans[TRAIT_IMPORT] = Span::Keep;
        spans[OTHER] = Span::Keep;
        PhpdocLineSpan { spans }
    }
}

impl Fixer for PhpdocLineSpan {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocLineSpanFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        for (element, span) in ELEMENTS.iter().zip(&mut f.spans) {
            if let Some(value) = options.get(element) {
                *span = match value.as_str() {
                    Some("single") => Span::Single,
                    Some("multi") => Span::Multi,
                    _ => Span::Keep,
                };
            }
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut awaits: Option<Scope> = None;
        // the scope each open brace starts; a class nested in a function documents its members again
        let mut scopes: Vec<Option<Scope>> = Vec::new();
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind == Kind::DocComment {
                let in_function = scopes.iter().rev().flatten().next() == Some(&Scope::Function);
                let in_class = scopes.last() == Some(&Some(Scope::Class));
                let element = element(s, i)
                    .filter(|_| !in_function || documents_declaration(s, i))
                    // "const" at the top level is no class element
                    .filter(|&element| in_class || matches!(element, CLASS | METHOD | FUNCTION))
                    .unwrap_or(OTHER);
                let v = match self.spans[element] {
                    Span::Keep => None,
                    Span::Multi => expanded(s, i),
                    Span::Single => single_line(&s.at(i).value),
                };
                if let Some(v) = v {
                    s.set_value(i, v);
                    changed = true;
                }
            } else if s.is_keyword(Some(i), b"function") {
                awaits = Some(Scope::Function);
            } else if s.is_class_like(i) && !s.is_punct(s.prev_meaningful(i), b"::") {
                awaits = Some(Scope::Class);
            } else if s.is_punct(Some(i), b";") {
                awaits = None;
            } else if s.is_punct(Some(i), b"{") {
                scopes.push(awaits.take());
            } else if s.is_punct(Some(i), b"}") {
                scopes.pop();
            }
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Function,
    Class,
}

/// A class or named function follows, which PHP-CS-Fixer also finds in a
/// function body.
fn documents_declaration(s: &Stream, i: usize) -> bool {
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        match s.kind(j) {
            Kind::Whitespace | Kind::Comment => {}
            Kind::AttributeStart => match s.attribute_end(j) {
                Some(end) => j = end,
                None => return false,
            },
            _ if s.is_any_keyword(Some(j), &[b"final", b"abstract", b"readonly"]) => {}
            _ if s.is_class_like(j) => return true,
            _ if s.is_keyword(Some(j), b"function") => {
                let mut name = s.next_meaningful(j);
                if s.is_punct(name, b"&") {
                    name = name.and_then(|amp| s.next_meaningful(amp));
                }
                return name.is_some_and(|name| s.kind(name) == Kind::Ident);
            }
            _ => return false,
        }
    }
    false
}

/// What follows, as an index of ELEMENTS: a class, function, constant, enum
/// case, method, property or trait import.
fn element(s: &Stream, i: usize) -> Option<usize> {
    let mut has_modifier = false;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        let at = Some(j);
        match s.kind(j) {
            Kind::Whitespace | Kind::Comment | Kind::Ident => {}
            Kind::AttributeStart => j = s.attribute_end(j)?,
            Kind::Variable => return has_modifier.then_some(PROPERTY),
            Kind::Punct if s.is_any_punct(at, &[b"?", b"|", b"&", b"\\"]) => {}
            Kind::Keyword => {
                if s.is_class_like(j) {
                    return Some(CLASS);
                }
                if s.is_keyword(at, b"function") {
                    let mut name = s.next_meaningful(j);
                    if s.is_punct(name, b"&") {
                        name = name.and_then(|amp| s.next_meaningful(amp));
                    }
                    if s.is_punct(name, b"(") {
                        return None;
                    }
                    return Some(if has_modifier { METHOD } else { FUNCTION });
                }
                for (keyword, element) in [
                    (&b"var"[..], PROPERTY),
                    (b"const", CONST),
                    (b"case", CASE),
                    (b"use", TRAIT_IMPORT),
                ] {
                    if s.is_keyword(at, keyword) {
                        return Some(element);
                    }
                }
                if s.is_property_modifier(j) || s.is_any_keyword(at, &[b"final", b"abstract"]) {
                    has_modifier = true;
                } else if !s.is_keyword(at, b"array") {
                    return None;
                }
            }
            _ => return None,
        }
    }
    None
}

/// The doc comment on one line, when only one of its lines has text.
fn single_line(v: &[u8]) -> Option<Vec<u8>> {
    let doc = Docblock::parse(v).filter(|doc| !doc.is_single_line())?;
    let mut texts = doc
        .lines
        .iter()
        .map(|line| crate::text::trim_space(&line.content))
        .filter(|text| !text.is_empty());
    let text = texts.next().unwrap_or_default();
    if texts.next().is_some() {
        return None;
    }
    Some([b"/** ", text, b" */"].concat())
}

fn expanded(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let v = &s.at(i).value;
    if v.contains(&b'\n') {
        return None;
    }
    let text = v.strip_prefix(b"/**")?.strip_suffix(b"*/")?;
    let text = crate::text::trim_space(text);
    let space = match i {
        0 => b"",
        _ if s.kind(i - 1) == Kind::Whitespace => s.at(i - 1).value.as_slice(),
        _ => b"",
    };
    let indent = match space.iter().rposition(|&c| c == b'\n') {
        Some(br) => &space[br + 1..],
        None => b"",
    };
    let gap: &[u8] = if text.is_empty() { b"" } else { b" " };
    Some([b"/**\n", indent, b" *", gap, text, b"\n", indent, b" */"].concat())
}
