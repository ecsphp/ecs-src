//! What Slevomat's ClassConstantTypeHint, ParameterTypeHint, PropertyTypeHint
//! and ReturnTypeHint sniffs share. Port of the helpers of blink's
//! `slevomat_typehints_native.go` and `slevomat_typehints_declared.go`.

use std::collections::HashMap;
use std::rc::Rc;

use crate::json::Value;
use crate::option_values::{config_bool, string_list};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_names::{NameKind, Names, content, function_paren, is_name};
use crate::slevomat_phpdoc::{
    Annotation, Docs, NodeId, ParsedDoc, TokType, Token, Tree, doc_closer, doc_open_before, print,
};
use crate::token::Kind;

/// Slevomat's TypeHint: the hint without whitespace and its tokens.
pub struct TypeHint {
    pub hint: String,
    pub start: usize,
}

/// What the `\s+` of Go's regexp takes.
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r')
}

pub fn without_whitespace(v: &[u8]) -> String {
    let v: Vec<u8> = v.iter().copied().filter(|&c| !is_ws(c)).collect();
    String::from_utf8_lossy(&v).into_owned()
}

fn text(f: &PhpcsFile, start: usize, end: usize) -> Vec<u8> {
    content(f, start, end)
}

/// TokenHelper::TYPE_HINT_TOKEN_CODES.
pub fn is_type_hint(f: &PhpcsFile, n: &Names, i: usize) -> bool {
    i < f.len()
        && (f.kind(i) == Kind::Ident
            || f.is_keyword(i, b"callable")
            || n.is_name_token(i)
            || n.is_type_operator(i))
}

/// TypeHintHelper::getStartPointer.
pub fn type_start(f: &PhpcsFile, n: &Names, end: usize) -> usize {
    let mut p = end;
    while p > 0 && (f.kind(p - 1) == Kind::Whitespace || is_type_hint(f, n, p - 1)) {
        p -= 1;
    }
    f.next_non_space(p).unwrap_or(p)
}

/// FunctionHelper::findReturnTypeHint of a "function".
pub fn return_type_hint(f: &PhpcsFile, function: usize) -> Option<TypeHint> {
    let open = function_paren(f, function)?;
    let mut colon = f.next_effective(f.closer(open)? + 1);
    if f.is_keyword(colon, b"use") {
        let o = colon.and_then(|c| f.next_effective(c + 1));
        let close = o.filter(|&o| f.is(o, b"(")).and_then(|o| f.closer(o))?;
        colon = f.next_effective(close + 1);
    }
    let colon = colon.filter(|&c| f.is(c, b":"))?;
    let start = f.next_effective(colon + 1)?;
    let after = f.next(start + 1, |j| f.is_any(j, &[b"{", b";"]))?;
    let end = f.prev_effective(after)?;
    let hint = without_whitespace(&text(f, start, end));
    Some(TypeHint { hint, start })
}

/// PropertyHelper::findTypeHint.
pub fn property_type_hint(f: &PhpcsFile, n: &Names, v: usize) -> Option<TypeHint> {
    let code_end = f.prev(v, |j| {
        f.is_any(j, &[b";", b"}", b"{", b","]) || (f.is(j, b"(") && !n.is_type_operator(j))
    });
    let floor = code_end.unwrap_or(0);
    let mut start = (floor..v).rev().find(|&j| !f.is_empty(j))?;
    for j in (floor..start).rev() {
        if crate::slevomat_phpdoc::is_modifier(f, j) {
            start = j;
        }
    }
    let end = (start..v).rev().find(|&j| is_type_hint(f, n, j))?;
    let mut type_start = type_start(f, n, end);
    if let Some(j) = (start..type_start).rev().find(|&j| !f.is_empty(j))
        && f.is(j, b"?")
    {
        type_start = j;
    }
    Some(TypeHint {
        hint: without_whitespace(&text(f, type_start, end)),
        start: type_start,
    })
}

/// The first token from start before limit that is no whitespace or comment.
fn next_effective_before(f: &PhpcsFile, start: usize, limit: usize) -> Option<usize> {
    (start..limit.min(f.len())).find(|&i| !f.is_empty(i))
}

/// An attribute of a "#[...]" group: its name.
pub fn attribute_names(f: &PhpcsFile, open: usize) -> Vec<Vec<u8>> {
    let Some(close) = f.closer(open) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut actual = Some(open);
    while let Some(at) = actual {
        let Some(start) = next_effective_before(f, at + 1, close) else {
            break;
        };
        let mut end = start;
        while end + 1 < f.len() && is_name(f, end + 1) {
            end += 1;
        }
        out.push(text(f, start, end));
        match next_effective_before(f, end + 1, close) {
            None => return out,
            Some(after) if f.is(after, b",") => actual = Some(after),
            Some(after) if f.is(after, b"(") && f.closer(after).is_some() => {
                let end = f.closer(after).unwrap_or(after);
                actual = next_effective_before(f, end + 1, close);
            }
            // upstream loops forever on such an attribute
            Some(_) => {
                out.pop();
                return out;
            }
        }
    }
    out
}

/// TypeHintHelper::isSimpleTypeHint.
pub fn is_simple(t: &str) -> bool {
    matches!(
        t,
        "int"
            | "integer"
            | "false"
            | "float"
            | "string"
            | "bool"
            | "boolean"
            | "callable"
            | "self"
            | "array"
            | "iterable"
            | "void"
            | "never"
    )
}

/// TypeHintHelper::isSimpleUnofficialTypeHints.
pub fn is_simple_unofficial(t: &str) -> bool {
    matches!(
        t,
        "null"
            | "mixed"
            | "scalar"
            | "numeric"
            | "true"
            | "object"
            | "resource"
            | "static"
            | "$this"
            | "array-key"
            | "list"
            | "non-empty-array"
            | "non-empty-list"
            | "empty"
            | "positive-int"
            | "non-positive-int"
            | "negative-int"
            | "non-negative-int"
            | "literal-int"
            | "int-mask"
            | "min"
            | "max"
            | "callable-array"
            | "callable-string"
    ) || t.to_ascii_lowercase().ends_with("-string")
}

/// TypeHintHelper::getFullyQualifiedTypeHint.
pub fn fully_qualified(d: &Docs, pointer: usize, t: &str) -> String {
    if is_simple(t) {
        return match t {
            "integer" => "int",
            "boolean" => "bool",
            _ => t,
        }
        .to_string();
    }
    let resolved = d.imports().resolve(pointer, NameKind::Class, t.as_bytes());
    String::from_utf8_lossy(&resolved).into_owned()
}

/// The trimmed source text of a phpdoc node.
pub fn raw(toks: &[Token], tree: &Tree, t: NodeId) -> String {
    let n = tree.node(t);
    let (Some(start), Some(end)) = (n.start, n.end) else {
        return String::new();
    };
    let v: String = (start..=end.min(toks.len().saturating_sub(1)))
        .filter(|&i| i < toks.len())
        .map(|i| toks[i].v.as_str())
        .collect();
    v.trim().to_string()
}

/// AnnotationTypeHelper::print.
pub fn print_type(toks: &[Token], tree: &Tree, t: NodeId) -> String {
    print(tree, t).unwrap_or_else(|| raw(toks, tree, t))
}

pub fn contains_static_or_this(tree: &Tree, t: NodeId) -> bool {
    let n = tree.node(t);
    match n.kind {
        "ThisTypeNode" => true,
        "IdentifierTypeNode" => n.name.eq_ignore_ascii_case("static"),
        "UnionTypeNode" | "IntersectionTypeNode" => tree
            .list(t, 0)
            .iter()
            .any(|&c| contains_static_or_this(tree, c)),
        _ => false,
    }
}

pub fn contains_just_two_types(tree: &Tree, t: NodeId) -> bool {
    match tree.node(t).kind {
        "NullableTypeNode" => tree.child(t, 0).is_some_and(|c| contains_one_type(tree, c)),
        "UnionTypeNode" | "IntersectionTypeNode" => tree.list(t, 0).len() == 2,
        _ => false,
    }
}

pub fn contains_one_type(tree: &Tree, t: NodeId) -> bool {
    match tree.node(t).kind {
        "IdentifierTypeNode" | "ThisTypeNode" | "GenericTypeNode" | "CallableTypeNode"
        | "ObjectShapeNode" | "ArrayShapeNode" | "ArrayTypeNode" => true,
        "ConstTypeNode" => tree.child(t, 0).is_some_and(|c| {
            matches!(
                tree.node(c).kind,
                "ConstExprIntegerNode" | "ConstExprFloatNode" | "ConstExprStringNode"
            )
        }),
        _ => false,
    }
}

/// AnnotationTypeHelper::getTypeHintFromOneType.
pub fn type_hint_from_one_type(toks: &[Token], tree: &Tree, t: NodeId) -> String {
    let n = tree.node(t);
    match n.kind {
        "GenericTypeNode" => {
            let name = tree
                .child(t, 0)
                .map_or_else(String::new, |c| print_type(toks, tree, c));
            match name.to_ascii_lowercase().as_str() {
                "non-empty-array" | "list" | "non-empty-list" => "array".to_string(),
                _ => name,
            }
        }
        "IdentifierTypeNode" => {
            let lc = n.name.to_ascii_lowercase();
            match lc.as_str() {
                "true" | "false" => "bool".to_string(),
                "positive-int" | "non-positive-int" | "negative-int" | "non-negative-int"
                | "literal-int" | "int-mask" => "int".to_string(),
                "callable-array" | "callable-string" => "callable".to_string(),
                "non-empty-array" | "list" | "non-empty-list" => "array".to_string(),
                _ if lc.ends_with("-string") => "string".to_string(),
                _ => n.name.clone(),
            }
        }
        "ArrayTypeNode" | "ArrayShapeNode" => "array".to_string(),
        "ObjectShapeNode" => "object".to_string(),
        "ConstTypeNode" => match tree.child(t, 0).map(|c| tree.node(c).kind) {
            Some("ConstExprIntegerNode") => "int".to_string(),
            Some("ConstExprFloatNode") => "float".to_string(),
            Some("ConstExprStringNode") => "string".to_string(),
            _ => print_type(toks, tree, t),
        },
        _ => print_type(toks, tree, t),
    }
}

/// The type hint split at its "|" and "&", which it keeps.
fn split_types(v: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut last = 0;
    for (i, c) in v.char_indices() {
        if c == '|' || c == '&' {
            out.push(&v[last..i]);
            out.push(&v[i..=i]);
            last = i + 1;
        }
    }
    out.push(&v[last..]);
    out
}

/// TypeHintHelper::normalize.
fn normalize(type_hint: &str) -> String {
    let owned;
    let mut type_hint = type_hint;
    if let Some(rest) = type_hint.strip_prefix('?') {
        owned = format!("{rest}|null");
        type_hint = &owned;
    }
    if matches!(
        type_hint,
        "never" | "never-return" | "never-returns" | "no-return"
    ) {
        return "never".to_string();
    }
    let mut delimiter = "|";
    let mut hints = Vec::new();
    for part in split_types(type_hint) {
        if part == "|" || part == "&" {
            delimiter = part;
            continue;
        }
        hints.push(part);
    }
    if hints.contains(&"mixed") {
        return "mixed".to_string();
    }
    let mut converted = Vec::new();
    for h in hints {
        match h {
            "scalar" if delimiter != "&" => converted.extend(["string", "int", "float", "bool"]),
            "numeric" if delimiter != "&" => converted.extend(["int", "float", "string"]),
            "array-key" if delimiter != "&" => converted.extend(["int", "string"]),
            _ => converted.push(h),
        }
    }
    let mut unique: Vec<&str> = Vec::new();
    for h in converted {
        if !unique.contains(&h) {
            unique.push(h);
        }
    }
    if unique.len() > 1 {
        for h in &mut unique {
            if *h == "void" {
                *h = "null";
            }
        }
    }
    unique.sort_unstable();
    unique.join(delimiter)
}

/// TypeHintHelper::typeHintEqualsAnnotation.
pub fn type_hint_equals_annotation(
    d: &Docs,
    pointer: usize,
    type_hint: &str,
    annotation: &str,
) -> bool {
    let a = normalize(type_hint);
    let b = normalize(annotation);
    let a = split_types(&a);
    let b = split_types(&b);
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(&b).all(|(x, y)| {
        !((*x == "|" || *x == "&") && x != y)
            && fully_qualified(d, pointer, x) == fully_qualified(d, pointer, y)
    })
}

/// DocCommentHelper::hasDocCommentDescription of a doc comment.
pub fn has_description(f: &PhpcsFile, open: usize) -> bool {
    for j in open + 1..doc_closer(f, open) {
        match f.doc(j) {
            Some(DocPart::Space | DocPart::Star) => {}
            Some(DocPart::Text) => return true,
            _ => return false,
        }
    }
    false
}

fn is_annotation_part(f: &PhpcsFile, i: usize) -> bool {
    i < f.len() && matches!(f.doc(i), Some(DocPart::Tag | DocPart::Text))
}

/// ParsedDocComment::getNodeStartPointer and getNodeEndPointer of a tag.
pub fn annotation_pointers(f: &PhpcsFile, p: &ParsedDoc, node: NodeId) -> (usize, usize) {
    let n = p.tree.node(node);
    let node_start = n.start.unwrap_or(0);
    let line = f.line(p.open) + p.toks[node_start].line - 1;
    let search = (p.open + 1..p.close)
        .find(|&i| f.line(i) == line)
        .unwrap_or(p.open + 1);
    let mut start = search;
    while start < f.len() && !is_annotation_part(f, start) {
        start += 1;
    }
    let node_text: String = n
        .end
        .map_or(0..0, |end| node_start..end + 1)
        .filter(|&i| i < p.toks.len())
        .map(|i| p.toks[i].v.as_str())
        .collect();
    let length = node_text.trim().len();
    let mut end = start;
    let mut total = 0;
    for i in start..f.len() {
        total += f.content(i).len();
        if total >= length {
            end = i;
            break;
        }
    }
    while end > 0 && !is_annotation_part(f, end) {
        end -= 1;
    }
    (start, end)
}

/// The text of a doc comment node with each line break as "\n".
pub fn doc_text(p: &ParsedDoc, n: NodeId) -> String {
    let node = p.tree.node(n);
    let Some(end) = node.end else {
        return String::new();
    };
    let mut out = String::new();
    for i in node.start.unwrap_or(0)..=end {
        let Some(t) = p.toks.get(i) else {
            break;
        };
        if t.t == TokType::PhpdocEol {
            out.push('\n');
        } else {
            out.push_str(&t.v);
        }
    }
    out
}

/// SuppressHelper::isSniffSuppressed.
pub fn is_suppressed(f: &PhpcsFile, d: &Docs, pointer: usize, name: &str) -> bool {
    let Some(open) = doc_open_before(f, pointer) else {
        return false;
    };
    let Some(p) = d.parse(open) else {
        return false;
    };
    d.annotations(open, "@phpcsSuppress").iter().any(|a| {
        let v = p.tree.value(a.node);
        let suppress = if p.tree.node(v).start.is_some() {
            let raw = raw(&p.toks, &p.tree, v);
            raw.split(' ').next().unwrap_or("").to_string()
        } else {
            String::new()
        };
        suppress == name || name.starts_with(&format!("{suppress}."))
    })
}

/// The enable* options and traversableTypeHints of the declared type hint
/// sniffs, as they are by default.
#[derive(Clone)]
pub struct Options {
    pub object: bool,
    pub static_: bool,
    pub mixed: bool,
    pub union: bool,
    pub intersection: bool,
    pub never: bool,
    pub standalone: bool,
    pub native: bool,
    pub traversable: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            object: true,
            static_: true,
            mixed: true,
            union: true,
            intersection: true,
            never: true,
            standalone: true,
            native: true,
            traversable: Vec::new(),
        }
    }
}

impl Options {
    /// The options of a configured sniff: what is not set keeps its default.
    pub fn from_config(config: &Value) -> Self {
        let mut o = Options::default();
        for (key, field) in [
            ("enableObjectTypeHint", &mut o.object),
            ("enableStaticTypeHint", &mut o.static_),
            ("enableMixedTypeHint", &mut o.mixed),
            ("enableUnionTypeHint", &mut o.union),
            ("enableIntersectionTypeHint", &mut o.intersection),
            ("enableNeverTypeHint", &mut o.never),
            ("enableStandaloneNullTrueFalseTypeHints", &mut o.standalone),
            ("enableNativeTypeHint", &mut o.native),
        ] {
            if let Some(v) = config_bool(config, key) {
                *field = v;
            }
        }
        let names = string_list(config, "traversableTypeHints").unwrap_or_default();
        o.traversable = names
            .iter()
            .map(|name| format!("\\{}", name.strip_prefix('\\').unwrap_or(name)))
            .collect();
        o
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HintKind {
    Parameter,
    Return,
    Property,
}

/// A parameter and its type hint.
pub struct Param {
    pub name: Vec<u8>,
    pub hint: Option<TypeHint>,
}

/// A @param or @var of a parameter, with its doc comment.
pub struct ParamAnnotation {
    pub a: Annotation,
    pub p: Rc<ParsedDoc>,
}

/// One pass of a declared type hint sniff over a file.
pub struct Ctx<'a> {
    pub f: &'a PhpcsFixer,
    pub d: Docs<'a>,
    pub n: Names<'a>,
    pub o: Options,
    pub sniff: &'static str,
}

impl<'a> Ctx<'a> {
    pub fn new(f: &'a PhpcsFixer, o: Options, sniff: &'static str) -> Self {
        let file: &'a PhpcsFile = f;
        Ctx {
            f,
            d: Docs::new(file),
            n: Names::new(file),
            o,
            sniff,
        }
    }

    pub fn name(&self, code: &str) -> String {
        format!("{}.{code}", self.sniff)
    }

    pub fn is_traversable(&self, t: &str) -> bool {
        t == "array" || t == "iterable" || self.o.traversable.iter().any(|x| x == t)
    }

    pub fn fq(&self, pointer: usize, t: &str) -> String {
        fully_qualified(&self.d, pointer, t)
    }

    fn is_type_defined(&self, pointer: usize, t: &str) -> bool {
        doc_open_before(self.f, pointer)
            .is_some_and(|open| self.d.is_type_defined_in_annotation(open, t))
    }

    /// AnnotationHelper::getAnnotations of a non-docblock pointer.
    pub fn annotations(
        &self,
        pointer: usize,
        name: &str,
    ) -> (Option<Rc<ParsedDoc>>, Vec<Annotation>) {
        let Some(open) = doc_open_before(self.f, pointer) else {
            return (None, Vec::new());
        };
        (self.d.parse(open), self.d.annotations(open, name))
    }

    pub fn is_suppressed(&self, pointer: usize, name: &str) -> bool {
        is_suppressed(self.f, &self.d, pointer, name)
    }

    /// The sniffs' reportUselessSuppress with SuppressHelper::removeSuppressAnnotation.
    pub fn report_useless_suppress(&self, pointer: usize, suppressed: bool, name: &str) {
        if !suppressed {
            return;
        }
        let f = self.f;
        let (p, annotations) = self.annotations(pointer, "@phpcsSuppress");
        let Some(p) = p else {
            return;
        };
        let found = annotations.iter().find(|a| {
            let v = p.tree.value(a.node);
            p.tree.node(v).start.is_some() && raw(&p.toks, &p.tree, v) == name
        });
        let Some(found) = found else {
            return;
        };
        let (start, end) = annotation_pointers(f, &p, found.node);
        let mut change_start = start;
        for j in (0..start).rev() {
            match f.doc(j) {
                Some(DocPart::Star) => {
                    change_start = j;
                    break;
                }
                Some(DocPart::Open) => break,
                _ => {}
            }
        }
        let change_end = next_star_or_close(f, end + 1) - 1;
        f.changeset(|| f.remove(change_start..change_end + 1));
    }

    /// Removes an annotation from the T_DOC_COMMENT_STAR before it, searched
    /// down to bound, to the token before the next star or closer from on.
    pub fn remove_annotation_line(&self, start: usize, bound: usize, from: usize) {
        let f = self.f;
        let change_start = (bound..start)
            .rev()
            .find(|&j| f.doc(j) == Some(DocPart::Star))
            .unwrap_or(start);
        let change_end = next_star_or_close(f, from) - 1;
        f.changeset(|| f.remove(change_start..change_end + 1));
    }

    /// AttributeHelper::hasAttribute(pointer, '\Override'), which only reads
    /// the first of the attribute groups before pointer.
    pub fn has_override(&self, pointer: usize) -> bool {
        let f = self.f;
        let mut opener = None;
        let mut from = pointer;
        loop {
            let mut found = None;
            for j in (0..from).rev() {
                if f.is_any(j, &[b";", b"{", b"}"]) {
                    break;
                }
                if f.kind(j) == Kind::AttributeEnd
                    && f.partner(j)
                        .is_some_and(|o| f.kind(o) == Kind::AttributeStart && f.closer(o).is_some())
                {
                    found = Some(j);
                    break;
                }
            }
            let Some(found) = found else {
                break;
            };
            let open = f.partner(found).unwrap_or(found);
            opener = Some(open);
            // the next search starts at the opener itself
            from = open + 1;
        }
        let Some(opener) = opener else {
            return false;
        };
        attribute_names(f, opener)
            .iter()
            .any(|name| self.d.imports().resolve(opener, NameKind::Class, name) == b"\\Override")
    }

    /// DocCommentHelper::hasInheritdocAnnotation.
    pub fn has_inheritdoc(&self, open: Option<usize>) -> bool {
        let Some(p) = open.and_then(|open| self.d.parse(open)) else {
            return false;
        };
        let mentions = |n: NodeId| {
            doc_text(&p, n)
                .to_ascii_lowercase()
                .contains("{@inheritdoc}")
        };
        p.tree.list(p.root, 0).iter().any(|&child| {
            let node = p.tree.node(child);
            match node.kind {
                "PhpDocTagNode" => {
                    let v = p.tree.value(child);
                    node.name.eq_ignore_ascii_case("@inheritdoc")
                        || (p.tree.node(v).start.is_some() && mentions(v))
                }
                "PhpDocTextNode" => mentions(child),
                _ => false,
            }
        })
    }

    /// AnnotationHelper::isAnnotationUseless.
    pub fn is_annotation_useless(
        &self,
        pointer: usize,
        th: Option<&TypeHint>,
        p: &ParsedDoc,
        a: &Annotation,
    ) -> bool {
        let tree = &p.tree;
        let Some(th) = th.filter(|_| !a.is_invalid(tree)) else {
            return false;
        };
        let v = tree.value(a.node);
        if has_tag_description(&p.toks, tree, v) {
            return false;
        }
        if tree.node(v).kind == "TypelessParamTagValueNode" {
            return true;
        }
        let Some(t) = tree.child(v, 0) else {
            return false;
        };
        let tn = tree.node(t);
        let without = th.hint.strip_prefix('?').unwrap_or(&th.hint);
        if self.is_traversable(&self.fq(pointer, without)) {
            let lc = tn.name.to_ascii_lowercase();
            if tn.kind != "IdentifierTypeNode" || lc != "array" && lc != "iterable" {
                return false;
            }
        }
        if contains_static_or_this(tree, t) {
            return false;
        }
        if contains_just_two_types(tree, t)
            || self.o.union
                && (tn.kind == "UnionTypeNode"
                    || tn.kind == "IdentifierTypeNode" && is_unofficial_union(&tn.name))
            || self.o.intersection && tn.kind == "IntersectionTypeNode"
        {
            return type_hint_equals_annotation(
                &self.d,
                pointer,
                &th.hint,
                &print_type(&p.toks, tree, t),
            );
        }
        match tn.kind {
            "ObjectShapeNode"
            | "ConstTypeNode"
            | "GenericTypeNode"
            | "CallableTypeNode"
            | "ConditionalTypeNode"
            | "ConditionalTypeForParameterNode" => return false,
            "IdentifierTypeNode" => {
                let lc = tn.name.to_ascii_lowercase();
                if lc == "true" || lc == "false" || lc == "null" {
                    return th.hint == lc && self.o.standalone;
                }
                if is_simple_unofficial(&lc) && tn.name != "object" && tn.name != "mixed" {
                    return false;
                }
            }
            _ => {}
        }
        type_hint_equals_annotation(
            &self.d,
            pointer,
            without,
            &from_one_type(&p.toks, tree, t, false, false),
        )
    }

    /// The type hint derivation the three sniffs share before their fix; None
    /// where upstream gives up.
    pub fn native_type_hint(
        &self,
        kind: HintKind,
        pointer: usize,
        toks: &[Token],
        tree: &Tree,
        original: NodeId,
        promoted: bool,
    ) -> Option<(String, bool)> {
        let mut t = original;
        if tree.node(t).kind == "NullableTypeNode" {
            t = tree.child(t, 0)?;
        }
        let t_kind = tree.node(t).kind;
        let mut can_try = self.o.union && t_kind == "UnionTypeNode";
        let mut nullable = false;
        let mut hints: Vec<String> = Vec::new();
        let mut traversable: Vec<String> = Vec::new();
        if contains_one_type(tree, t) {
            hints.push(from_one_type(toks, tree, t, false, self.o.standalone));
        } else if t_kind == "UnionTypeNode" || t_kind == "IntersectionTypeNode" {
            for &inner in tree.list(t, 0) {
                if !contains_one_type(tree, inner) {
                    return None;
                }
                let h = from_one_type(toks, tree, inner, can_try, false);
                if h.eq_ignore_ascii_case("null") {
                    nullable = true;
                    continue;
                }
                let inner_kind = tree.node(inner).kind;
                if inner_kind != "ArrayTypeNode"
                    && inner_kind != "ArrayShapeNode"
                    && self.is_traversable(&self.fq(pointer, &h))
                {
                    append_unique(&mut traversable, h.clone());
                }
                hints.push(h);
            }
            if traversable.len() > 1 && !can_try {
                return None;
            }
        }
        hints = unique(hints);
        let has_array = tree
            .list(t, 0)
            .iter()
            .any(|&n| tree.node(n).kind == "ArrayTypeNode");
        if !traversable.is_empty() && has_array {
            let union = if kind == HintKind::Property {
                self.o.union
            } else {
                can_try
            };
            hints = self.traversable_type_hints(pointer, toks, tree, t, union);
        }
        if hints.is_empty() {
            return None;
        }
        let mut converted = Vec::new();
        for h in hints {
            if self.o.union && is_unofficial_union(&h) {
                can_try = true;
                converted.extend(unofficial_union(&h).iter().map(|s| s.to_string()));
            } else {
                converted.push(h);
            }
        }
        let mut converted = unique(converted);
        if converted.len() > 1
            && (t_kind == "UnionTypeNode" && !can_try
                || t_kind == "IntersectionTypeNode" && !self.o.intersection)
        {
            return None;
        }
        for h in &mut converted {
            if kind == HintKind::Property && h == "callable" {
                return None;
            }
            if can_try && h == "false" {
                continue;
            }
            if kind == HintKind::Parameter && promoted && h == "callable" {
                return None;
            }
            let valid = match kind {
                HintKind::Parameter => {
                    is_valid_type_hint(h, self.o.object, false, self.o.mixed, self.o.standalone)
                }
                HintKind::Return => is_valid_type_hint(
                    h,
                    self.o.object,
                    self.o.static_,
                    self.o.mixed,
                    self.o.standalone,
                ),
                HintKind::Property => {
                    is_valid_type_hint(h, true, false, self.o.mixed, self.o.standalone)
                }
            };
            if !valid || self.is_type_defined(pointer, h) {
                return None;
            }
            if kind == HintKind::Return
                && matches!(
                    h.as_str(),
                    "void" | "never" | "never-return" | "never-returns" | "no-return"
                )
            {
                return None;
            }
            match h.as_str() {
                "integer" => *h = "int".to_string(),
                "boolean" => *h = "bool".to_string(),
                _ => {}
            }
        }
        if tree.node(original).kind == "NullableTypeNode" {
            nullable = true;
        }
        if converted.iter().any(|h| h == "mixed") {
            return Some(("mixed".to_string(), nullable));
        }
        if tree.node(original).kind == "IntersectionTypeNode" {
            return Some((converted.join("&"), nullable));
        }
        let mut hint = converted.join("|");
        if nullable {
            if converted.len() > 1 {
                hint.push_str("|null");
            } else {
                hint.insert(0, '?');
            }
        }
        Some((hint, nullable))
    }

    /// AnnotationTypeHelper::getTraversableTypeHintsFromType.
    fn traversable_type_hints(
        &self,
        pointer: usize,
        toks: &[Token],
        tree: &Tree,
        t: NodeId,
        union: bool,
    ) -> Vec<String> {
        let hints: Vec<String> = tree
            .list(t, 0)
            .iter()
            .filter(|&&inner| {
                matches!(
                    tree.node(inner).kind,
                    "GenericTypeNode" | "ThisTypeNode" | "IdentifierTypeNode"
                )
            })
            .map(|&inner| from_one_type(toks, tree, inner, false, false))
            .collect();
        if !union && hints.len() > 1 {
            return Vec::new();
        }
        if hints
            .iter()
            .any(|h| !self.is_traversable(&self.fq(pointer, h)))
        {
            return Vec::new();
        }
        hints
    }

    /// AnnotationTypeHelper::containsTraversableType.
    pub fn contains_traversable(&self, pointer: usize, tree: &Tree, t: NodeId) -> bool {
        let n = tree.node(t);
        let child = |k: usize| {
            tree.child(t, k)
                .is_some_and(|c| self.contains_traversable(pointer, tree, c))
        };
        match n.kind {
            "GenericTypeNode" | "ArrayShapeNode" | "ArrayTypeNode" => true,
            "IdentifierTypeNode" => self.is_traversable(&self.fq(pointer, &n.name)),
            "UnionTypeNode" | "IntersectionTypeNode" => tree
                .list(t, 0)
                .iter()
                .any(|&c| self.contains_traversable(pointer, tree, c)),
            "ConditionalTypeNode" => child(2) || child(3),
            "ConditionalTypeForParameterNode" => child(1) || child(2),
            _ => false,
        }
    }

    /// AnnotationTypeHelper::containsItemsSpecificationForTraversable.
    pub fn contains_items_specification(
        &self,
        pointer: usize,
        tree: &Tree,
        t: NodeId,
        inside: bool,
    ) -> bool {
        let n = tree.node(t);
        let child = |k: usize, inside: bool| {
            tree.child(t, k)
                .is_some_and(|c| self.contains_items_specification(pointer, tree, c, inside))
        };
        match n.kind {
            "GenericTypeNode" => tree
                .list(t, 1)
                .iter()
                .all(|&g| self.contains_items_specification(pointer, tree, g, true)),
            "ArrayShapeNode" | "ObjectShapeNode" => tree.list(t, 0).iter().all(|&item| {
                tree.child(item, 1)
                    .is_some_and(|v| self.contains_items_specification(pointer, tree, v, true))
            }),
            "NullableTypeNode" | "ArrayTypeNode" => child(0, true),
            "IdentifierTypeNode" => {
                if self.is_type_defined(pointer, &n.name) {
                    return true;
                }
                inside && !self.is_traversable(&self.fq(pointer, &n.name))
            }
            "ThisTypeNode" | "ConstTypeNode" | "CallableTypeNode" => inside,
            "UnionTypeNode" | "IntersectionTypeNode" => tree.list(t, 0).iter().any(|&inner| {
                let i = tree.node(inner);
                if !inside && i.kind == "IdentifierTypeNode" && i.name.eq_ignore_ascii_case("null")
                {
                    return false;
                }
                self.contains_items_specification(pointer, tree, inner, inside)
            }),
            "ConditionalTypeNode" => child(2, inside) || child(3, inside),
            "ConditionalTypeForParameterNode" => child(1, inside) || child(2, inside),
            _ => false,
        }
    }

    /// FunctionHelper::returnsValue.
    pub fn returns_value(&self, function: usize) -> bool {
        let f = self.f;
        let Some(closer) = f.scope_closer(function) else {
            return false;
        };
        let Some(first) = f.partner(closer).map(|o| o + 1) else {
            return false;
        };
        let scopes = f.scopes();
        let level = |i: usize| {
            let conditions = scopes.conditions(i);
            conditions
                .iter()
                .rev()
                .find(|&&c| scopes.codes[c] == "function")
                .map_or(0, |&c| scopes.conditions(c).len() + 1)
        };
        let first_level = level(first);
        for i in first..closer {
            if f.kind(i) == Kind::Keyword
                && f.orig(i).len() >= 5
                && f.orig(i)[..5].eq_ignore_ascii_case(b"yield")
                && level(i) == first_level
            {
                return true;
            }
        }
        for i in first..closer {
            if f.is_keyword(i, b"return") && level(i) == first_level {
                return !f.is(f.next_effective(i + 1), b";");
            }
        }
        false
    }

    /// FunctionHelper::getParametersTypeHints.
    pub fn parameters(&self, function: usize) -> Vec<Param> {
        let f = self.f;
        let n = &self.n;
        let Some(open) = function_paren(f, function) else {
            return Vec::new();
        };
        let close = f.closer(open).unwrap_or(open);
        let mut out: Vec<Param> = Vec::new();
        for i in open + 1..close {
            if f.kind(i) != Kind::Variable {
                continue;
            }
            let name = f.content(i).to_vec();
            let mut hint = None;
            let before = (0..i)
                .rev()
                .find(|&j| !(f.is_empty(j) || f.is_any(j, &[b"&", b"..."])));
            if let Some(before) = before.filter(|&b| is_type_hint(f, n, b)) {
                let mut start = before;
                while start > 0
                    && (f.kind(start - 1) == Kind::Whitespace || is_type_hint(f, n, start - 1))
                {
                    start -= 1;
                }
                let mut start = f.next_non_space(start).unwrap_or(start);
                if let Some(p) = f.prev_effective(start)
                    && f.is(p, b"?")
                    && n.is_nullable_mark(p)
                {
                    start = p;
                }
                hint = Some(TypeHint {
                    hint: without_whitespace(&text(f, start, before)),
                    start,
                });
            }
            match out.iter_mut().find(|p| p.name == name) {
                Some(p) => p.hint = hint,
                None => out.push(Param { name, hint }),
            }
        }
        out
    }

    pub fn parameter_pointer(&self, function: usize, name: &[u8]) -> Option<usize> {
        let f = self.f;
        let open = function_paren(f, function)?;
        let close = f.closer(open)?;
        (open + 1..close).find(|&i| f.kind(i) == Kind::Variable && f.content(i) == name)
    }

    /// FunctionHelper::getValidParametersAnnotations, or
    /// getValidPrefixedParametersAnnotations with prefixes.
    pub fn parameter_annotations(
        &self,
        function: usize,
        prefixes: &[&str],
    ) -> HashMap<Vec<u8>, ParamAnnotation> {
        let f = self.f;
        let mut out = HashMap::new();
        let tags: &[&str] = if prefixes.is_empty() { &[""] } else { prefixes };
        for prefix in tags {
            if function_name(f, function) == b"__construct"
                && let Some(open) = function_paren(f, function)
            {
                let close = f.closer(open).unwrap_or(open);
                for i in open + 1..close {
                    if f.kind(i) != Kind::Variable {
                        continue;
                    }
                    let (p, vars) = self.annotations(i, &format!("@{prefix}var"));
                    if let (Some(p), Some(a)) = (p, vars.into_iter().next()) {
                        out.insert(f.content(i).to_vec(), ParamAnnotation { a, p });
                    }
                }
            }
            let (p, params) = self.annotations(function, &format!("@{prefix}param"));
            let Some(p) = p else {
                continue;
            };
            for a in params {
                if a.is_invalid(&p.tree) {
                    continue;
                }
                let v = p.tree.value(a.node);
                let name = if p.tree.node(v).kind == "TypelessParamTagValueNode" {
                    typeless_name(&p.toks, &p.tree, v)
                } else {
                    p.tree.node(v).text.clone()
                };
                out.insert(
                    name.into_bytes(),
                    ParamAnnotation {
                        a,
                        p: Rc::clone(&p),
                    },
                );
            }
        }
        out
    }
}

fn typeless_name(toks: &[Token], tree: &Tree, v: NodeId) -> String {
    let n = tree.node(v);
    let Some(end) = n.end else {
        return String::new();
    };
    (n.start.unwrap_or(0)..=end)
        .take_while(|&i| i < toks.len())
        .find(|&i| toks[i].t == TokType::Variable)
        .map_or_else(String::new, |i| toks[i].v.clone())
}

/// The T_DOC_COMMENT_STAR or T_DOC_COMMENT_CLOSE_TAG from from on.
fn next_star_or_close(f: &PhpcsFile, from: usize) -> usize {
    (from..f.len())
        .find(|&j| matches!(f.doc(j), Some(DocPart::Star | DocPart::Close)))
        .unwrap_or(f.len())
}

/// FunctionHelper::getName.
pub fn function_name(f: &PhpcsFile, function: usize) -> Vec<u8> {
    let open = function_paren(f, function).unwrap_or(function);
    (function + 1..open)
        .find(|&j| matches!(f.kind(j), Kind::Ident | Kind::Keyword))
        .map_or_else(Vec::new, |j| f.content(j).to_vec())
}

/// A @param, @var or @return value with a description.
fn has_tag_description(toks: &[Token], tree: &Tree, v: NodeId) -> bool {
    let n = tree.node(v);
    let Some(v_end) = n.end else {
        return false;
    };
    let in_range = |i: usize| i <= v_end && i < toks.len();
    if n.kind == "TypelessParamTagValueNode" {
        let mut i = n.start.unwrap_or(0);
        while in_range(i) {
            match toks[i].t {
                TokType::HorizontalWs
                | TokType::PhpdocEol
                | TokType::Reference
                | TokType::Variadic => {}
                TokType::Variable => return non_blank(toks, i + 1, Some(v_end)),
                _ => return true,
            }
            i += 1;
        }
        return false;
    }
    let Some(t) = tree.child(v, 0) else {
        return false;
    };
    let mut i = tree.node(t).end.map_or(0, |e| e + 1);
    let skip_ws = |i: &mut usize| {
        while in_range(*i) && matches!(toks[*i].t, TokType::HorizontalWs | TokType::PhpdocEol) {
            *i += 1;
        }
    };
    match n.kind {
        "ParamTagValueNode" => {
            while in_range(i) {
                skip_ws(&mut i);
                if in_range(i) && matches!(toks[i].t, TokType::Reference | TokType::Variadic) {
                    i += 1;
                    continue;
                }
                break;
            }
            if in_range(i) && toks[i].t == TokType::Variable {
                i += 1;
            }
        }
        "VarTagValueNode" => {
            skip_ws(&mut i);
            if in_range(i) && matches!(toks[i].t, TokType::Variable | TokType::ThisVariable) {
                i += 1;
            }
        }
        _ => {}
    }
    non_blank(toks, i, Some(v_end))
}

fn non_blank(toks: &[Token], from: usize, to: Option<usize>) -> bool {
    let Some(to) = to else {
        return false;
    };
    (from..=to)
        .take_while(|&i| i < toks.len())
        .any(|i| !matches!(toks[i].t, TokType::HorizontalWs | TokType::PhpdocEol))
}

fn is_unofficial_union(t: &str) -> bool {
    matches!(t, "scalar" | "numeric" | "array-key")
}

fn unofficial_union(t: &str) -> &'static [&'static str] {
    match t {
        "scalar" => &["string", "int", "float", "bool"],
        "numeric" => &["int", "float", "string"],
        _ => &["int", "string"],
    }
}

/// AnnotationTypeHelper::getTypeHintFromOneType of the declared sniffs.
fn from_one_type(toks: &[Token], tree: &Tree, t: NodeId, union: bool, standalone: bool) -> String {
    let n = tree.node(t);
    match n.kind {
        "IdentifierTypeNode" => {
            let lc = n.name.to_ascii_lowercase();
            match lc.as_str() {
                "true" => return if standalone { "true" } else { "bool" }.to_string(),
                "false" => return if union || standalone { "false" } else { "bool" }.to_string(),
                "positive-int" | "non-positive-int" | "negative-int" | "non-negative-int"
                | "literal-int" | "int-mask" => return "int".to_string(),
                "callable-array" | "callable-string" => return "callable".to_string(),
                _ => {}
            }
            if lc.ends_with("-string") {
                return "string".to_string();
            }
            match lc.as_str() {
                "non-empty-array" | "list" | "non-empty-list" => "array".to_string(),
                _ => n.name.clone(),
            }
        }
        "CallableTypeNode" => tree
            .child(t, 0)
            .map_or_else(String::new, |c| print_type(toks, tree, c)),
        "UnionTypeNode" | "IntersectionTypeNode" | "NullableTypeNode" => type_string(toks, tree, t),
        _ => type_hint_from_one_type(toks, tree, t),
    }
}

/// The __toString of a union, intersection or nullable type, which, unlike
/// the Printer, wraps unions and intersections in parentheses.
fn type_string(toks: &[Token], tree: &Tree, t: NodeId) -> String {
    match tree.node(t).kind {
        kind @ ("UnionTypeNode" | "IntersectionTypeNode") => {
            let sep = if kind == "IntersectionTypeNode" {
                " & "
            } else {
                " | "
            };
            let parts: Vec<String> = tree
                .list(t, 0)
                .iter()
                .map(|&inner| type_string(toks, tree, inner))
                .collect();
            format!("({})", parts.join(sep))
        }
        "NullableTypeNode" => format!(
            "?{}",
            tree.child(t, 0)
                .map_or_else(String::new, |c| type_string(toks, tree, c))
        ),
        _ => print_type(toks, tree, t),
    }
}

/// TypeHintHelper::isValidTypeHint.
fn is_valid_type_hint(t: &str, object: bool, static_: bool, mixed: bool, standalone: bool) -> bool {
    if is_simple(t) {
        return true;
    }
    match t {
        "object" => object,
        "static" => static_,
        "mixed" => mixed,
        "null" | "true" | "false" => standalone,
        _ => !is_simple_unofficial(t),
    }
}

fn append_unique(list: &mut Vec<String>, v: String) {
    if !list.contains(&v) {
        list.push(v);
    }
}

fn unique(list: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for v in list {
        append_unique(&mut out, v);
    }
    out
}
