//! Native types made of phpdoc ones, like PHP-CS-Fixer's
//! AbstractPhpdocToTypeDeclarationFixer makes them.

use std::collections::BTreeMap;

use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{is_class_name, tag_of, types_range};
use crate::json::Value;
use crate::stream::Stream;
use crate::symbols::{Scope, Symbols};
use crate::text::{is_hspace, is_pcre_space, skip_chars, trim_space};
use crate::token::{Kind, Token};
use crate::type_expression::{identifier, members};

/// A native type, whose name can be a union.
#[derive(Clone, PartialEq, Eq)]
pub struct NativeType {
    pub name: Vec<u8>,
    pub is_nullable: bool,
}

/// What a type is declared for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Return,
    Param,
    Property,
}

impl Place {
    fn skips(self, ty: &[u8]) -> bool {
        match self {
            Place::Return | Place::Property => matches!(ty, b"resource" | b"null"),
            Place::Param => matches!(ty, b"resource" | b"static" | b"void"),
        }
    }
}

/// One tag of a doc comment.
pub struct Annotation {
    content: Vec<u8>,
    types: Option<(usize, usize)>,
}

impl Annotation {
    pub fn types(&self) -> Option<&[u8]> {
        self.types.map(|(start, end)| &self.content[start..end])
    }

    /// Annotation::getVariableName
    pub fn variable(&self) -> Option<&[u8]> {
        let v = &self.content;
        let skip_space = |i: usize| skip_chars(v, i, is_pcre_space);
        let start = match self.types {
            Some((start, end)) => {
                return variable_at(v, skip_space(end)).or_else(|| variable_at(v, start));
            }
            None => v.iter().position(|&c| c == b'@')?,
        };
        variable_at(v, skip_space(skip_chars(v, start, |c| !is_pcre_space(c))))
    }
}

/// The variable at i, after "&" and "...".
fn variable_at(v: &[u8], mut i: usize) -> Option<&[u8]> {
    for sign in [&b"&"[..], b"..."] {
        if v[i..].starts_with(sign) {
            i = skip_chars(v, i + sign.len(), is_pcre_space);
        }
    }
    let end = identifier(v, i + 1).filter(|_| v.get(i) == Some(&b'$'))?;
    Some(&v[i..end])
}

/// The annotations with one of the tags.
pub fn annotations_of(doc: &[u8], tags: &[&[u8]]) -> Vec<Annotation> {
    let lines = split_lines(doc);
    annotations(&lines)
        .iter()
        .filter_map(|annotation| {
            let tag = tag_of(&lines[annotation.start]);
            let content = lines[annotation.start..=annotation.end].concat();
            tags.contains(&tag).then(|| Annotation {
                types: types_range(&content, tag),
                content,
            })
        })
        .collect()
}

/// The phpstan and psalm types that the doc comment defines or imports.
pub fn local_types(doc: &[u8]) -> Vec<Vec<u8>> {
    let defined = annotations_of(doc, &[b"phpstan-type", b"psalm-type"]);
    let imported = annotations_of(doc, &[b"phpstan-import-type", b"psalm-import-type"]);
    let defined = defined.iter().filter_map(Annotation::types);
    let imported = imported
        .iter()
        .filter_map(|annotation| import_alias(&annotation.content).or_else(|| annotation.types()));
    defined.chain(imported).map(<[u8]>::to_vec).collect()
}

/// The "Bar" of "Foo from Baz as Bar"
fn import_alias(content: &[u8]) -> Option<&[u8]> {
    let content = trim_space(content);
    let start = content.iter().rposition(|c| c.is_ascii_whitespace())? + 1;
    let before = trim_space(&content[..start]);
    let is_alias = before.ends_with(b" as") && identifier(content, start) == Some(content.len());
    is_alias.then(|| &content[start..])
}

/// The doc comment of the function at i.
pub fn function_doc(s: &Stream, i: usize) -> Option<usize> {
    let modifiers: &[&[u8]] = &[
        b"abstract",
        b"final",
        b"private",
        b"protected",
        b"public",
        b"static",
    ];
    (0..i)
        .rev()
        .find(|&j| {
            !matches!(s.kind(j), Kind::Whitespace | Kind::Comment)
                && !s.is_any_keyword(Some(j), modifiers)
        })
        .filter(|&j| s.kind(j) == Kind::DocComment)
}

/// The options of the PhpdocTo*Type fixers.
#[derive(Clone)]
pub struct TypeOptions {
    pub scalar_types: bool,
    pub union_types: bool,
    /// Types to declare as another one
    pub types_map: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Default for TypeOptions {
    fn default() -> Self {
        TypeOptions {
            scalar_types: true,
            union_types: true,
            types_map: Vec::new(),
        }
    }
}

impl TypeOptions {
    pub fn with_config(&self, options: &Value) -> Self {
        let mut o = self.clone();
        if let Some(v) = options.get("scalar_types").and_then(Value::as_bool) {
            o.scalar_types = v;
        }
        if let Some(v) = options.get("union_types").and_then(Value::as_bool) {
            o.union_types = v;
        }
        if let Some(Value::Object(entries)) = options.get("types_map") {
            let strings = entries
                .iter()
                .filter_map(|(from, to)| Some((from.as_bytes().to_vec(), to.as_str()?.into())));
            o.types_map = strings.collect();
        }
        o
    }
}

/// The names of classes in one namespace, and how to declare them.
pub struct ClassNames {
    namespace: Vec<u8>,
    imports: Vec<(Vec<u8>, Vec<u8>)>,
    options: TypeOptions,
}

impl ClassNames {
    pub fn new(symbols: &Symbols, scope: &Scope, options: &TypeOptions) -> Self {
        let imports = symbols.class_imports(scope).into_iter();
        ClassNames {
            namespace: scope.name.clone(),
            imports: imports.map(|import| (import.short, import.full)).collect(),
            options: options.clone(),
        }
    }

    /// The full name of the class, without a leading "\".
    fn full(&self, name: &[u8]) -> Vec<u8> {
        if let Some(full) = name.strip_prefix(b"\\") {
            return full.to_vec();
        }
        let import = self.imports.iter().find(|(short, _)| short == name);
        match import {
            Some((_, full)) => full.clone(),
            None if self.namespace.is_empty() => name.to_vec(),
            None => [self.namespace.as_slice(), b"\\", name].concat(),
        }
    }

    pub fn is(&self, name: &[u8], class: &[u8]) -> bool {
        self.full(name).eq_ignore_ascii_case(class)
    }
}

/// The native type for phpdoc types, None when there is none.
pub fn native_type(types: &[u8], place: Place, names: &ClassNames) -> Option<NativeType> {
    let ty = single_type(types, place, names).or_else(|| union_type(types, place, names))?;
    is_valid(&ty, place, names).then_some(ty)
}

fn allows_null(members: &[&[u8]]) -> bool {
    members
        .iter()
        .any(|ty| matches!(*ty, b"null" | b"mixed") || ty.starts_with(b"?"))
}

/// getCommonTypeInfo
fn single_type(types: &[u8], place: Place, names: &ClassNames) -> Option<NativeType> {
    let (members, _) = members(types);
    let is_nullable = allows_null(&members);
    let mut name = common_type(&members, names)?;
    if is_nullable && name == b"void" {
        return None;
    }
    if name == b"static" && place != Place::Return {
        name = b"self".to_vec();
    }
    if place.skips(&name) {
        return None;
    }
    let options = &names.options;
    // the last entry of a key given twice counts, as in a PHP array
    if let Some((_, to)) = options.types_map.iter().rfind(|(from, _)| *from == name) {
        name = to.clone();
    }
    let is_scalar = matches!(name.as_slice(), b"bool" | b"float" | b"int" | b"string");
    let is_declared = if is_scalar {
        options.scalar_types
    } else {
        is_class_name(&name)
    };
    is_declared.then_some(NativeType { name, is_nullable })
}

/// TypeExpression::getCommonType
fn common_type(members: &[&[u8]], names: &ClassNames) -> Option<Vec<u8>> {
    let mut common: Option<Vec<u8>> = None;
    for &ty in members.iter().filter(|&&ty| ty != b"null") {
        let ty = outer_type(ty.strip_prefix(b"?").unwrap_or(ty));
        common = Some(match common {
            Some(common) if common != ty => parent_type(&common, ty, names)?.to_vec(),
            _ => ty.to_vec(),
        });
    }
    common
}

/// "array" for "int[]" and the name for a generic, shape or callable.
fn outer_type(ty: &[u8]) -> &[u8] {
    let is_space = |c: &u8| matches!(c, b' ' | b'\t');
    let before_bracket = ty.strip_suffix(b"]").map(|ty| {
        let end = ty.iter().rposition(|c| !is_space(c));
        end.map(|end| ty[end])
    });
    if before_bracket == Some(Some(b'[')) {
        return b"array";
    }
    let open = ty
        .iter()
        .position(|c| matches!(c, b'<' | b'{' | b'('))
        .filter(|&open| open > 0)
        .unwrap_or(ty.len());
    let end = (1..=open)
        .find(|&end| skip_chars(ty, end, is_hspace) >= open)
        .unwrap_or(open);
    without_alias(&ty[..end])
}

fn without_alias(ty: &[u8]) -> &[u8] {
    match ty {
        b"boolean" | b"false" | b"true" => b"bool",
        b"callback" => b"callable",
        b"double" | b"real" => b"float",
        b"integer" => b"int",
        b"list" => b"array",
        _ => ty,
    }
}

/// TypeExpression::getParentType
fn parent_type(a: &[u8], b: &[u8], names: &ClassNames) -> Option<&'static [u8]> {
    let both = [a, b];
    let is_iterable = |ty: &[u8]| {
        matches!(ty, b"array" | b"iterable")
            || (!is_builtin(ty) && names.full(ty) == b"Traversable")
    };
    if both.iter().all(|ty| is_iterable(ty)) {
        return Some(b"iterable");
    }
    let is_own_class = both.iter().all(|ty| matches!(*ty, b"self" | b"static"));
    // the namespace makes another class of "self"
    (is_own_class && names.namespace.is_empty()).then_some(b"self")
}

fn is_builtin(ty: &[u8]) -> bool {
    matches!(
        ty,
        b"array"
            | b"bool"
            | b"callable"
            | b"false"
            | b"float"
            | b"int"
            | b"iterable"
            | b"mixed"
            | b"never"
            | b"null"
            | b"object"
            | b"resource"
            | b"string"
            | b"true"
            | b"void"
    )
}

/// getUnionTypes
fn union_type(types: &[u8], place: Place, names: &ClassNames) -> Option<NativeType> {
    let (members, glue) = members(types);
    if glue != Some(b'|') || !names.options.union_types {
        return None;
    }
    let mut is_nullable = allows_null(&members);
    let mut union: Vec<Vec<u8>> = Vec::new();
    for ty in members.into_iter().filter(|&ty| ty != b"null") {
        if place.skips(ty) {
            return None;
        }
        let ty = single_type(ty, place, names)?;
        is_nullable |= ty.is_nullable;
        if !union.contains(&ty.name) {
            union.push(ty.name);
        }
    }
    let all = |names: &[&[u8]]| union.iter().all(|ty| names.contains(&ty.as_slice()));
    if all(&[b"array", b"Traversable", b"iterable"])
        || (place == Place::Return && all(&[b"null", b"void", b"never"]))
    {
        return None;
    }
    if is_nullable {
        union.push(b"null".to_vec());
    }
    Some(NativeType {
        name: union.join(&b'|'),
        is_nullable: false,
    })
}

/// PHP accepts the type there.
fn is_valid(ty: &NativeType, place: Place, names: &ClassNames) -> bool {
    let parts = ty.parts();
    let has = |name: &[u8]| parts.iter().any(|part| part == name);
    let is_class = |part: &Vec<u8>| !is_builtin(part);
    if parts.len() > 1 {
        let full = |part: &Vec<u8>| names.full(part).to_ascii_lowercase();
        let has_duplicate = parts.iter().enumerate().any(|(at, part)| {
            let mut others = parts[..at].iter();
            others.any(|other| other == part || (is_class(part) && full(other) == full(part)))
        });
        let holds_all = has(b"void") || has(b"never") || (has(b"mixed") && !ty.is_nullable);
        let holds_other = (has(b"iterable")
            && (has(b"array") || parts.iter().any(|part| names.is(part, b"Traversable"))))
            || (has(b"object") && parts.iter().any(is_class));
        if has_duplicate || holds_all || holds_other {
            return false;
        }
    }
    place != Place::Property || !(has(b"callable") || has(b"void") || has(b"never"))
}

impl NativeType {
    /// The types in the union, lowercased.
    pub fn parts(&self) -> Vec<Vec<u8>> {
        let name = self.name.to_ascii_lowercase();
        let mut parts: Vec<Vec<u8>> = name
            .split(|&c| c == b'|')
            .map(|part| {
                let short = part.strip_prefix(b"\\").unwrap_or(part);
                if is_builtin(short) { short } else { part }.to_vec()
            })
            .collect();
        if self.is_nullable {
            parts.push(b"null".to_vec());
        }
        parts
    }

    /// The tokens that declare the type; None when its name is a reserved word.
    pub fn tokens(&self) -> Option<Vec<Token>> {
        let source = [b"<?php function f(): ", self.name.as_slice(), b" {}"].concat();
        let code = Stream::from_source(&source);
        let colon = code.next_punct(0, &[b":"])?;
        let end = code.next_punct(colon, &[b"{"])?;
        let mut tokens = code.tokens()[colon + 2..end - 1].to_vec();
        let is_slash = |t: Option<&Token>| t.is_some_and(|t| t.value == b"\\");
        for i in 0..tokens.len() {
            let name = tokens[i].value.to_ascii_lowercase();
            let is_magic = name.starts_with(b"__") && name.ends_with(b"__");
            if tokens[i].kind != Kind::Keyword && !is_magic {
                continue;
            }
            let is_qualified =
                is_slash(i.checked_sub(1).map(|p| &tokens[p])) || is_slash(tokens.get(i + 1));
            if is_qualified {
                tokens[i].kind = Kind::Ident;
            } else if !matches!(name.as_slice(), b"array" | b"callable" | b"static") {
                return None;
            }
        }
        // PHP has no "\int"
        let is_native =
            |t: &Token| t.kind == Kind::Ident && is_builtin(&t.value) && !is_slash(Some(t));
        let mut at = 0;
        while at + 1 < tokens.len() {
            let starts_name = at == 0 || !matches!(tokens[at - 1].kind, Kind::Ident);
            if is_slash(Some(&tokens[at])) && starts_name && is_native(&tokens[at + 1]) {
                tokens.remove(at);
            }
            at += 1;
        }
        if self.is_nullable && self.name != b"mixed" {
            tokens.insert(0, Token::new(Kind::Punct, b"?"));
        }
        Some(tokens)
    }

    /// PHP accepts the default value that follows the variable at i.
    pub fn accepts_default(&self, s: &Stream, i: usize, place: Place) -> bool {
        let Some(equals) = s
            .next_meaningful(i)
            .filter(|&equals| s.is_punct(Some(equals), b"="))
        else {
            return true;
        };
        let Some(mut value) = s.next_meaningful(equals) else {
            return true;
        };
        if s.is_any_punct(Some(value), &[b"-", b"+", b"\\"]) {
            value = s.next_meaningful(value).unwrap_or(value);
        }
        let t = s.at(value);
        let is_float = |v: &[u8]| {
            let is_hex = v.starts_with(b"0x") || v.starts_with(b"0X");
            v.contains(&b'.') || (!is_hex && v.iter().any(|c| matches!(c, b'e' | b'E')))
        };
        let accepted: &[&[u8]] = match t.value.to_ascii_lowercase().as_slice() {
            _ if t.kind == Kind::Number && is_float(&t.value) => &[b"float"],
            _ if t.kind == Kind::Number => &[b"int", b"float"],
            _ if t.kind == Kind::String => &[b"string"],
            b"[" | b"array" => &[b"array", b"iterable"],
            b"true" | b"false" => &[b"bool"],
            b"null" if place == Place::Param => return true,
            b"null" => &[b"null"],
            _ => return true,
        };
        let end = match t.value.as_slice() {
            b"[" => s.match_forward(value),
            _ => Some(value),
        };
        let next = end.and_then(|end| s.next_meaningful(end));
        if t.value != b"array" && !s.is_any_punct(next, &[b",", b";", b")"]) {
            return true; // an expression
        }
        let parts = self.parts();
        parts
            .iter()
            .any(|part| part == b"mixed" || accepted.contains(&part.as_slice()))
    }

    /// PHP accepts the type for the function, whose body returns and yields so.
    pub fn accepts_body(&self, s: &Stream, function: usize, names: &ClassNames) -> bool {
        let parts = self.parts();
        let has = |name: &[u8]| parts.iter().any(|part| part == name);
        if let Some(allowed) = magic_return_type(s, function) {
            let fits = |part: &Vec<u8>| {
                allowed.contains(&part.as_slice())
                    || (allowed.contains(&&b"object"[..]) && !is_builtin(part))
            };
            return parts.iter().all(fits);
        }
        if !s.is_keyword(Some(function), b"function") {
            return true;
        }
        let body = body_of(s, function);
        if body.yields {
            let classes: &[&[u8]] = &[b"Generator", b"Iterator", b"Traversable"];
            return has(b"mixed")
                || has(b"object")
                || has(b"iterable")
                || parts
                    .iter()
                    .any(|part| classes.iter().any(|class| names.is(part, class)));
        }
        let is_empty = has(b"void") || has(b"never");
        !(body.returns_value && is_empty) && !(body.returns_nothing && !has(b"void"))
    }
}

/// The return types that PHP allows for a magic method.
fn magic_return_type(s: &Stream, function: usize) -> Option<&'static [&'static [u8]]> {
    if !s.in_class_like_body(function) {
        return None;
    }
    let mut name = s.next_meaningful(function)?;
    if s.is_punct(Some(name), b"&") {
        name = s.next_meaningful(name)?;
    }
    Some(match s.at(name).value.to_ascii_lowercase().as_slice() {
        b"__construct" | b"__destruct" => &[],
        b"__clone" | b"__set" | b"__unset" | b"__unserialize" | b"__wakeup" => &[b"void"],
        b"__isset" => &[b"bool"],
        b"__serialize" | b"__sleep" => &[b"array"],
        b"__debuginfo" => &[b"array", b"null"],
        b"__set_state" => &[b"object"],
        b"__tostring" => &[b"string"],
        _ => return None,
    })
}

#[derive(Default)]
pub struct Body {
    pub returns_value: bool,
    pub returns_nothing: bool,
    pub yields: bool,
}

/// How the function ends, without what functions and classes in it do.
pub fn body_of(s: &Stream, function: usize) -> Body {
    let mut body = Body::default();
    let Some(open) = s
        .next_punct(function, &[b"{", b";"])
        .filter(|&open| s.is_punct(Some(open), b"{"))
    else {
        return body;
    };
    let end = s.match_forward(open).unwrap_or(s.len());
    let mut i = open + 1;
    while i < end {
        let is_nested =
            s.is_keyword(Some(i), b"function") || (s.is_class_like(i) && !s.is_member_name(i));
        if is_nested && let Some(open) = s.next_punct(i, &[b"{"]) {
            i = s.match_forward(open).unwrap_or(end);
        } else if s.is_keyword(Some(i), b"fn")
            && let Some(arrow) = s.next_punct(i, &[b"=>"])
        {
            i = arrow;
        } else if s.kind(i) == Kind::Keyword
            && s.at(i).value.to_ascii_lowercase().starts_with(b"yield")
        {
            body.yields = true;
        } else if s.is_keyword(Some(i), b"return") {
            let ends = s
                .next_meaningful(i)
                .is_none_or(|next| s.is_punct(Some(next), b";") || s.kind(next) == Kind::CloseTag);
            body.returns_nothing |= ends;
            body.returns_value |= !ends;
        }
        i += 1;
    }
    body
}

/// Inserts the tokens, each before the index that the stream had.
pub fn insert_all(s: &mut Stream, inserts: BTreeMap<usize, Vec<Token>>) -> bool {
    let changed = !inserts.is_empty();
    for (i, tokens) in inserts.into_iter().rev() {
        s.insert_slice_at(i, tokens);
    }
    changed
}
