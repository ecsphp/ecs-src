use crate::calls::relex;
use crate::doc_comments::{doc_before, has_description};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::imports::resolve;
use crate::json::Value;
use crate::phpdoc_parser::{DocTag, DocType, TypeKind, tags};
use crate::signatures::{is_closure, parameters, return_hint};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::with_options::with_options;

/// Removes doc comments of functions that only repeat the native types.
pub struct UselessFunctionDocComment;

impl Fixer for UselessFunctionDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/UselessFunctionDocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "traversableTypeHints": classes whose doc comment says what they hold,
    /// like an array.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names = sniff_properties::strings(options, "traversableTypeHints");
        let traversable: Vec<Vec<u8>> = names
            .unwrap_or_default()
            .into_iter()
            .map(|name| match name.starts_with('\\') {
                true => name.into_bytes(),
                false => format!("\\{name}").into_bytes(),
            })
            .collect();
        with_options(UselessFunctionDocComment, traversable, |traversable, s| {
            fix_with(traversable, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&[], s)
    }
}

fn fix_with(traversable: &[Vec<u8>], s: &mut Stream) -> bool {
    let mut changed = false;
    // one more comment before the function can be useless as well
    while remove_docs(s, traversable) {
        changed = true;
    }
    changed
}

fn remove_docs(s: &mut Stream, traversable: &[Vec<u8>]) -> bool {
    let mut docs: Vec<usize> = (0..s.len())
        .filter(|&i| s.is_keyword(Some(i), b"function") && !is_closure(s, i))
        .filter_map(|i| {
            doc_before(s, i).filter(|&doc| is_useless(s, i, &s.at(doc).value, traversable))
        })
        .collect();
    docs.dedup();
    for &doc in &docs {
        let end = s.next_meaningful(doc).unwrap_or(s.len());
        (doc..end).for_each(|i| s.clear(i));
    }
    if !docs.is_empty() {
        relex(s);
    }
    !docs.is_empty()
}

fn is_useless(s: &Stream, function: usize, doc: &[u8], traversable: &[Vec<u8>]) -> bool {
    let repeats = |s: &Stream, at: usize, tag: &DocTag, hint: Option<Vec<u8>>| {
        repeats(s, at, tag, hint, traversable)
    };
    let inherits = |part: &[u8]| part.eq_ignore_ascii_case(b"{@inheritdoc}");
    if has_description(doc) || doc.windows(13).any(inherits) {
        return false;
    }
    let Some(tags) = tags(doc) else {
        return false;
    };
    let is_named = |tag: &DocTag, name: &[u8]| doc[tag.name.clone()] == *name;
    if tags
        .iter()
        .any(|tag| !is_named(tag, b"@param") && !is_named(tag, b"@return"))
    {
        return false;
    }
    let returns = tags.iter().find(|tag| is_named(tag, b"@return"));
    if let Some(tag) = returns
        && !repeats(s, function, tag, return_hint(s, function))
    {
        return false;
    }
    let parameters = parameters(s, function);
    let params: Vec<&DocTag> = tags
        .iter()
        .filter(|tag| is_named(tag, b"@param") && tag.is_valid)
        .collect();
    let variable = |tag: &DocTag| doc[tag.variable.clone().unwrap_or_default()].to_vec();
    for (at, &tag) in params.iter().enumerate() {
        let name = variable(tag);
        if params[at + 1..].iter().any(|other| variable(other) == name) {
            continue;
        }
        let parameter = parameters.iter().rfind(|p| s.at(p.variable).value == name);
        if parameter.is_none_or(|p| !repeats(s, function, tag, p.hint.clone())) {
            return false;
        }
    }
    let is_constructor = s
        .next_meaningful(function)
        .is_some_and(|name| s.at(name).value == b"__construct");
    !is_constructor
        || parameters.iter().all(|p| {
            let name = &s.at(p.variable).value;
            let doc = doc_before(s, p.variable).filter(|&doc| doc > function);
            let is_documented = params.iter().any(|tag| variable(tag) == *name);
            let var = doc.filter(|_| !is_documented).and_then(|doc| {
                let doc = &s.at(doc).value;
                let tags = crate::phpdoc_parser::tags(doc)?;
                tags.into_iter()
                    .find(|tag| doc[tag.name.clone()] == *b"@var")
            });
            var.is_none_or(|tag| repeats(s, function, &tag, p.hint.clone()))
        })
}

/// The tag says nothing more than the native type.
fn repeats(
    s: &Stream,
    at: usize,
    tag: &DocTag,
    hint: Option<Vec<u8>>,
    traversable: &[Vec<u8>],
) -> bool {
    let Some(hint) = hint.filter(|_| tag.is_valid && !tag.has_description) else {
        return false;
    };
    let Some(t) = &tag.doc_type else {
        return true;
    };
    let single = hint.strip_prefix(b"?").unwrap_or(&hint);
    let name = t.text.to_ascii_lowercase();
    let is_name = t.kind == TypeKind::Name;
    let is_traversable = matches!(single, b"array" | b"iterable")
        || !traversable.is_empty() && traversable.contains(&resolve(s, at, single));
    if is_traversable
        && !(is_name && matches!(name.as_slice(), b"array" | b"iterable"))
        || has_late_static(t)
    {
        return false;
    }
    let is_pair =
        matches!(t.kind, TypeKind::Union | TypeKind::Intersection) && t.members.len() == 2;
    if is_pair || t.kind == TypeKind::Nullable {
        return is_same(s, at, &hint, &t.text);
    }
    is_name && !is_narrower(&name) && is_same(s, at, single, &t.text)
}

fn has_late_static(t: &DocType) -> bool {
    t.kind == TypeKind::This
        || t.kind == TypeKind::Name && t.text.eq_ignore_ascii_case(b"static")
        || t.kind != TypeKind::Array && t.members.iter().any(has_late_static)
}

/// No native type has this name or says as much.
fn is_narrower(name: &[u8]) -> bool {
    matches!(
        name,
        b"null"
            | b"scalar"
            | b"numeric"
            | b"true"
            | b"false"
            | b"resource"
            | b"static"
            | b"array-key"
            | b"list"
            | b"non-empty-array"
            | b"non-empty-list"
            | b"empty"
            | b"positive-int"
            | b"non-positive-int"
            | b"negative-int"
            | b"non-negative-int"
            | b"literal-int"
            | b"int-mask"
            | b"min"
            | b"max"
            | b"callable-array"
            | b"callable-string"
    ) || name.ends_with(b"-string")
}

fn is_same(s: &Stream, at: usize, hint: &[u8], doc: &[u8]) -> bool {
    let (hint, doc) = (split(hint), split(doc));
    hint == doc
        || hint.separator == doc.separator
            && hint.types.len() == doc.types.len()
            && hint
                .types
                .iter()
                .zip(&doc.types)
                .all(|(a, b)| a == b || resolve(s, at, a) == resolve(s, at, b))
}

#[derive(PartialEq)]
struct Types {
    types: Vec<Vec<u8>>,
    separator: u8,
}

/// The types in alphabetical order, with "null" for "?".
fn split(types: &[u8]) -> Types {
    let nullable = types.strip_prefix(b"?").map(|t| [t, b"|null"].concat());
    let types = nullable.as_deref().unwrap_or(types);
    let is_separator = |c: &u8| matches!(c, b'|' | b'&');
    let separator = types.iter().copied().rfind(|c| is_separator(c));
    let mut parts: Vec<Vec<u8>> = Vec::new();
    for part in types.split(is_separator) {
        let same: &[&[u8]] = match part {
            b"scalar" if separator != Some(b'&') => &[b"string", b"int", b"float", b"bool"],
            b"numeric" if separator != Some(b'&') => &[b"int", b"float", b"string"],
            b"array-key" if separator != Some(b'&') => &[b"int", b"string"],
            _ => &[part],
        };
        parts.extend(same.iter().map(|part| part.to_vec()));
    }
    if parts.iter().any(|part| part == b"mixed") {
        parts = vec![b"mixed".to_vec()];
    }
    parts.sort();
    parts.dedup();
    if let [part] = parts.as_mut_slice()
        && matches!(
            part.as_slice(),
            b"never-return" | b"never-returns" | b"no-return"
        )
    {
        *part = b"never".to_vec();
    }
    let separator = separator.filter(|_| parts.len() > 1).unwrap_or(0);
    if parts.len() > 1 {
        for part in parts.iter_mut().filter(|part| *part == b"void") {
            *part = b"null".to_vec();
        }
        parts.sort();
    }
    Types {
        types: parts,
        separator,
    }
}
