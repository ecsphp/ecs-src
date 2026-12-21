use crate::calls::is_attribute;
use crate::class_like::{body_open, owners};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::in_strings;
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::{Kind, Token};

/// Uses "self" in a class for its own name.
pub struct RequireSelfReference;

impl Fixer for RequireSelfReference {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireSelfReferenceSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireSelfReferenceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let references = references(s);
        for &(start, end) in references.iter().rev() {
            s.replace_range(start, end, vec![Token::new(Kind::Ident, b"self")]);
        }
        !references.is_empty()
    }
}

/// First and last token of the names that a class uses for itself.
fn references(s: &Stream) -> Vec<(usize, usize)> {
    let is_class = |i: usize| {
        s.is_any_keyword(Some(i), &[b"class", b"interface", b"enum"]) && s.is_class_like(i)
    };
    let names: Vec<usize> = (0..s.len())
        .filter(|&i| is_class(i) && !s.is_anonymous_class(i))
        .filter_map(|i| s.next_meaningful(i))
        .filter(|&i| s.kind(i) == Kind::Ident)
        .collect();
    let is_own_name = |i: usize| names.iter().any(|&name| s.at(name).value == s.at(i).value);
    let is_used = |i: usize| s.kind(i) == Kind::Ident && !names.contains(&i) && is_own_name(i);
    if names.is_empty() || !(0..s.len()).any(is_used) {
        return Vec::new();
    }
    let symbols = Symbols::new(s);
    let (owners, in_strings) = (owners(s), in_strings(s));
    let mut classes = vec![None; s.len()];
    for scope in &symbols.scopes {
        let imports = symbols.class_imports(scope);
        let resolve = |name: &[u8]| {
            if let Some(full) = name.strip_prefix(b"\\") {
                return full.to_vec();
            }
            let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
            let import = imports
                .iter()
                .rev()
                .find(|import| import.short.eq_ignore_ascii_case(first));
            if let Some(import) = import {
                return [&import.full, &name[first.len()..]].concat();
            }
            in_namespace(&scope.name, name)
        };
        for i in scope.start..=scope.end {
            if owners[i].is_none() || in_strings[i] || !symbols.is_class_reference(i) {
                continue;
            }
            let start = (0..i)
                .rev()
                .take_while(|&j| symbols.is_name_part(j))
                .last()
                .unwrap_or(i);
            let name: Vec<u8> = s.tokens()[start..=i]
                .iter()
                .flat_map(|t| t.value.to_vec())
                .collect();
            classes[i] = Some((start, resolve(&name), &scope.name));
        }
    }
    let in_anonymous_header = |i: usize| {
        (0..i).any(|j| s.is_anonymous_class(j) && body_open(s, j).is_some_and(|open| i < open))
    };
    let mut references = Vec::new();
    for (i, class) in classes.iter().enumerate() {
        if let Some((start, name, namespace)) = class
            && let Some(owner) =
                owners[i].filter(|&owner| is_class(owner) && !s.is_anonymous_class(owner))
            && let Some(own_name) = s.next_meaningful(owner)
            && in_namespace(namespace, &s.at(own_name).value) == *name
            && !s.is_keyword(catch_of(s, *start), b"catch")
            && !is_attribute(s, i)
            && !in_anonymous_header(i)
        {
            references.push((*start, i));
        }
    }
    references
}

fn in_namespace(namespace: &[u8], name: &[u8]) -> Vec<u8> {
    if namespace.is_empty() {
        return name.to_vec();
    }
    [namespace, b"\\", name].concat()
}

/// What is before the parenthesis around a list of exceptions: "self" can not be caught.
fn catch_of(s: &Stream, i: usize) -> Option<usize> {
    let is_list = |&j: &usize| {
        s.at(j).is_trivia() || s.kind(j) == Kind::Ident || s.is_any_punct(Some(j), &[b"|", b"\\"])
    };
    let open = (0..i).rev().find(|j| !is_list(j))?;
    s.prev_meaningful(open)
        .filter(|_| s.is_punct(Some(open), b"("))
}
