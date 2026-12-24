use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the docblocks of classes, functions and members on several lines.
pub struct PhpdocLineSpan;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut awaits: Option<Scope> = None;
        // the scope each open brace starts; a class nested in a function documents its members again
        let mut scopes: Vec<Option<Scope>> = Vec::new();
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind == Kind::DocComment {
                let in_function = scopes.iter().rev().flatten().next() == Some(&Scope::Function);
                if (!in_function || documents_declaration(s, i))
                    && documents_element(s, i)
                    && let Some(v) = expanded(s, i)
                {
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

/// A class, function, constant, enum case, method or property follows.
fn documents_element(s: &Stream, i: usize) -> bool {
    let mut has_modifier = false;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        let at = Some(j);
        match s.kind(j) {
            Kind::Whitespace | Kind::Comment | Kind::Ident => {}
            Kind::AttributeStart => match s.attribute_end(j) {
                Some(end) => j = end,
                None => return false,
            },
            Kind::Variable => return has_modifier,
            Kind::Punct if s.is_any_punct(at, &[b"?", b"|", b"&", b"\\"]) => {}
            Kind::Keyword => {
                if s.is_class_like(j)
                    || s.is_any_keyword(at, &[b"function", b"fn", b"const", b"case", b"var"])
                {
                    return true;
                }
                if s.is_keyword(at, b"use") {
                    return false;
                }
                has_modifier |=
                    s.is_property_modifier(j) || s.is_any_keyword(at, &[b"final", b"abstract"]);
            }
            _ => return false,
        }
    }
    false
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
