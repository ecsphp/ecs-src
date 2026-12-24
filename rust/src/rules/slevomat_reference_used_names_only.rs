use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use super::slevomat_fully_qualified_class_name_in_annotation::{
    is_simple, is_simple_unofficial, is_type_name,
};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::option_values::string_list;
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{
    Import, Imports, NameKind, Names, Reference, content, first_open_tag, has_namespace,
    is_class_keyword, last_part, namespaces, without_root,
};
use crate::slevomat_phpdoc::{
    Docs, NodeId, doc_closer, fix_annotation, is_defined_constant, is_doc_open, nodes_by_type,
};
use crate::stream::Stream;
use crate::token::Kind;

/// A namespace to import in the place of the names in it, under an alias.
#[derive(Clone, Default, PartialEq)]
pub struct PartialUse {
    pub namespace: String,
    pub alias: String,
}

/// Imports names that are written in full.
#[derive(Clone)]
pub struct ReferenceUsedNamesOnly {
    pub search_annotations: bool,
    pub allow_fully_qualified_exceptions: bool,
    pub allow_fully_qualified_global_classes: bool,
    pub allow_fully_qualified_global_functions: bool,
    pub allow_fallback_global_functions: bool,
    pub allow_fully_qualified_global_constants: bool,
    pub allow_fallback_global_constants: bool,
    pub allow_when_no_namespace: bool,
    pub allow_partial_uses: bool,
    pub allow_fully_qualified_name_for_colliding_classes: bool,
    pub allow_fully_qualified_name_for_colliding_functions: bool,
    pub allow_fully_qualified_name_for_colliding_constants: bool,
    pub special_exception_names: Vec<String>,
    pub ignored_names: Vec<String>,
    pub namespaces_required_to_use: Vec<String>,
    /// The option lists something, be it empty names only.
    pub any_namespace_required_to_use: bool,
    pub namespaces_allowed_to_use_partially: Vec<PartialUse>,
    pub namespaces_required_to_use_partially: Vec<PartialUse>,
}

impl Default for ReferenceUsedNamesOnly {
    fn default() -> Self {
        ReferenceUsedNamesOnly {
            search_annotations: false,
            allow_fully_qualified_exceptions: false,
            allow_fully_qualified_global_classes: false,
            allow_fully_qualified_global_functions: false,
            allow_fallback_global_functions: true,
            allow_fully_qualified_global_constants: false,
            allow_fallback_global_constants: true,
            allow_when_no_namespace: true,
            allow_partial_uses: true,
            allow_fully_qualified_name_for_colliding_classes: false,
            allow_fully_qualified_name_for_colliding_functions: false,
            allow_fully_qualified_name_for_colliding_constants: false,
            special_exception_names: Vec::new(),
            ignored_names: Vec::new(),
            namespaces_required_to_use: Vec::new(),
            any_namespace_required_to_use: false,
            namespaces_allowed_to_use_partially: Vec::new(),
            namespaces_required_to_use_partially: Vec::new(),
        }
    }
}

impl Fixer for ReferenceUsedNamesOnly {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/ReferenceUsedNamesOnlySniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        for (key, field) in [
            ("searchAnnotations", &mut rule.search_annotations),
            (
                "allowFullyQualifiedExceptions",
                &mut rule.allow_fully_qualified_exceptions,
            ),
            (
                "allowFullyQualifiedGlobalClasses",
                &mut rule.allow_fully_qualified_global_classes,
            ),
            (
                "allowFullyQualifiedGlobalFunctions",
                &mut rule.allow_fully_qualified_global_functions,
            ),
            (
                "allowFallbackGlobalFunctions",
                &mut rule.allow_fallback_global_functions,
            ),
            (
                "allowFullyQualifiedGlobalConstants",
                &mut rule.allow_fully_qualified_global_constants,
            ),
            (
                "allowFallbackGlobalConstants",
                &mut rule.allow_fallback_global_constants,
            ),
            ("allowWhenNoNamespace", &mut rule.allow_when_no_namespace),
            ("allowPartialUses", &mut rule.allow_partial_uses),
            (
                "allowFullyQualifiedNameForCollidingClasses",
                &mut rule.allow_fully_qualified_name_for_colliding_classes,
            ),
            (
                "allowFullyQualifiedNameForCollidingFunctions",
                &mut rule.allow_fully_qualified_name_for_colliding_functions,
            ),
            (
                "allowFullyQualifiedNameForCollidingConstants",
                &mut rule.allow_fully_qualified_name_for_colliding_constants,
            ),
        ] {
            if let Some(v) = options.get(key).and_then(Value::as_bool) {
                *field = v;
            }
        }
        if let Some(names) = string_list(options, "specialExceptionNames") {
            rule.special_exception_names = names;
        }
        if let Some(names) = string_list(options, "ignoredNames") {
            rule.ignored_names = names;
        }
        if let Some(names) = string_list(options, "namespacesRequiredToUse") {
            let listed = options.get("namespacesRequiredToUse");
            rule.any_namespace_required_to_use = listed.is_some_and(|list| !list.is_empty());
            rule.namespaces_required_to_use = names;
        }
        if let Some(names) = string_list(options, "namespacesAllowedToUsePartially") {
            rule.namespaces_allowed_to_use_partially = partial_uses(&names);
        }
        if let Some(names) = string_list(options, "namespacesRequiredToUsePartially") {
            rule.namespaces_required_to_use_partially = partial_uses(&names);
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_default = !self.search_annotations
            && self.allow_fallback_global_functions
            && self.allow_fallback_global_constants;
        if is_default && !s.tokens().iter().any(|t| t.is(Kind::Punct, b"\\")) {
            return false;
        }
        let src = s.render();
        let aborted = Cell::new(false);
        let changed = fix_file(s, |f| {
            if !aborted.get() && !self.process(f) {
                aborted.set(true);
            }
        });
        if aborted.get() && changed {
            s.replace_range(0, s.len() - 1, lex(&src));
            return false;
        }
        changed
    }
}

/// normalizePartialUseNamespaces: "Some\\Name as Alias", a repeated namespace
/// keeps its first place.
fn partial_uses(settings: &[String]) -> Vec<PartialUse> {
    let mut out: Vec<PartialUse> = Vec::new();
    for setting in settings {
        let (namespace, alias) = split_alias(setting.trim());
        let namespace = namespace.trim_start_matches('\\').to_string();
        let alias = alias.to_string();
        match out.iter_mut().find(|p| p.namespace == namespace) {
            Some(known) => known.alias = alias,
            None => out.push(PartialUse { namespace, alias }),
        }
    }
    out
}

/// The parts of preg_match('~^(.+?)\s+as\s+(.+)$~is'), trimmed.
fn split_alias(setting: &str) -> (&str, &str) {
    let bytes = setting.as_bytes();
    let is_space = |i: usize| {
        bytes
            .get(i)
            .is_some_and(|c| c.is_ascii_whitespace() || *c == 0x0b)
    };
    let spaces = |from: usize| (from..).find(|&i| !is_space(i)).unwrap_or(from);
    for start in 1..bytes.len() {
        let word = spaces(start);
        let is_as = bytes
            .get(word..word + 2)
            .is_some_and(|w| w.eq_ignore_ascii_case(b"as"));
        if word == start || !is_as || !is_space(word + 2) {
            continue;
        }
        let alias = spaces(word + 2);
        if alias < bytes.len() {
            return (setting[..start].trim(), setting[alias..].trim());
        }
    }
    (setting, "")
}

/// Where a name stands.
#[derive(Clone, Copy)]
enum Source {
    Code,
    Attribute,
    /// The doc comment and its IdentifierTypeNode.
    Annotation(usize, NodeId),
    /// The doc comment and its ConstFetchNode.
    AnnotationConstant(usize, NodeId),
}

struct Found {
    reference: Reference,
    source: Source,
}

fn found(source: Source, reference: Reference) -> Found {
    Found { reference, source }
}

static FUNCTIONS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("../slevomat_function_names.txt")
        .lines()
        .collect()
});

/// function_exists() in the PHP that runs ECS.
fn function_exists(name: &[u8]) -> bool {
    let name = String::from_utf8_lossy(name).to_lowercase();
    FUNCTIONS.contains(name.strip_prefix('\\').unwrap_or(&name))
}

/// NamespaceHelper::isTypeInNamespace.
fn is_in_namespace(name: &[u8], namespace: &str) -> bool {
    let name = [without_root(name), b"\\"].concat();
    name.starts_with(format!("{namespace}\\").as_bytes())
}

fn lists(names: &[String], name: &[u8]) -> bool {
    names.iter().any(|n| n.as_bytes() == name)
}

impl ReferenceUsedNamesOnly {
    /// getReferences: those of code, attributes and, when searched, annotations.
    fn references(&self, f: &PhpcsFile, names: &Names, docs: &Docs, open_tag: usize) -> Vec<Found> {
        let code = names.references(open_tag).into_iter();
        let attributes = names.attribute_references(open_tag).into_iter();
        let mut out: Vec<Found> = code
            .map(|reference| found(Source::Code, reference))
            .chain(attributes.map(|reference| found(Source::Attribute, reference)))
            .collect();
        if !self.search_annotations {
            return out;
        }
        let class = |name: &str, open: usize| Reference {
            in_string: false,
            name: name.as_bytes().to_vec(),
            start: open,
            end: open,
            kind: NameKind::Class,
        };
        let mut open = open_tag + 1;
        while open < f.len() {
            if !is_doc_open(f, open) {
                open += 1;
                continue;
            }
            if let Some(doc) = docs.parse(open) {
                let tree = &doc.tree;
                for a in &doc.annotations {
                    for n in nodes_by_type(tree, a.node, "IdentifierTypeNode") {
                        let name = &tree.node(n).name;
                        let lower = name.to_lowercase();
                        if !is_simple(&lower) && !is_simple_unofficial(&lower) && is_type_name(name)
                        {
                            out.push(found(Source::Annotation(open, n), class(name, open)));
                        }
                    }
                    for n in nodes_by_type(tree, a.node, "ConstFetchNode") {
                        let name = &tree.node(n).class_name;
                        out.push(found(
                            Source::AnnotationConstant(open, n),
                            class(name, open),
                        ));
                    }
                }
            }
            open = doc_closer(f, open) + 1;
        }
        out
    }

    fn is_required_to_be_used(&self, name: &[u8]) -> bool {
        let namespaces = &self.namespaces_required_to_use;
        let partially = &self.namespaces_required_to_use_partially;
        namespaces.iter().any(|ns| is_in_namespace(name, ns))
            || partially
                .iter()
                .any(|p| p.namespace.as_bytes() == without_root(name))
            || !self.any_namespace_required_to_use
    }

    /// False where Slevomat throws.
    fn process(&self, f: &PhpcsFixer) -> bool {
        let Some(open_tag) = first_open_tag(f) else {
            return true;
        };
        let has_no_namespace = namespaces(f).is_empty();
        if has_no_namespace && !self.allow_when_no_namespace {
            return true;
        }
        let names = Names::new(f);
        let docs = Docs::new(f);
        let imports = Imports::new(f);
        let references = self.references(f, &names, &docs, open_tag);
        let code = references
            .iter()
            .filter(|found| matches!(found.source, Source::Code))
            .map(|found| &found.reference);
        let declared = Declared::new(f, &names, &imports, code);
        let mut errors = Vec::new();
        for found in &references {
            let reference = &found.reference;
            let (name, kind) = (&reference.name, reference.kind);
            let known = imports.at(reference.start);
            let canonical = without_root(name);
            let unqualified = last_part(canonical);
            let lower = unqualified.to_ascii_lowercase();
            // the sniff puts the name in the place of the string
            if matches!(lower.as_slice(), b"true" | b"false" | b"null") || reference.in_string {
                continue;
            }
            let import_named = |name: &[u8]| {
                let mut same_kind = known.iter().filter(|import| import.kind == kind);
                same_kind.find(|import| kind.is_same(&import.name, name))
            };
            let is_qualified = name.starts_with(b"\\")
                || (has_no_namespace && has_namespace(name) && !starts_with_import(name, known));
            let is_fallback = !is_qualified
                && !has_namespace(name)
                && !has_no_namespace
                && import_named(name).is_none();
            let is_function_fallback = kind == NameKind::Function
                && is_fallback
                && !declared.functions.contains(&name.to_ascii_lowercase())
                && function_exists(name);
            let is_constant_fallback = kind == NameKind::Constant
                && is_fallback
                && !declared.constants.contains(name)
                && is_defined_constant(&String::from_utf8_lossy(name));
            let is_imported = || {
                let mut same_kind = known.iter().filter(|import| import.kind == kind);
                same_kind.any(|import| import.full_name == canonical)
            };
            if is_qualified
                && !is_imported()
                && self.collides(&declared, found, import_named(unqualified))
            {
                continue;
            }
            if (!is_qualified && !is_function_fallback && !is_constant_fallback)
                || (is_qualified && !self.is_required_to_be_used(name))
            {
                continue;
            }
            let is_exception = name.ends_with(b"Exception")
                || name == b"\\Throwable"
                || (name.ends_with(b"Error") && !has_namespace(name))
                || lists(&self.special_exception_names, canonical);
            if is_exception
                && !lists(&self.ignored_names, canonical)
                && self.allow_fully_qualified_exceptions
            {
                continue;
            }
            if is_qualified && !has_namespace(name) && has_no_namespace {
                if !self.fix_without_namespace(f, &docs, found) {
                    return false;
                }
                continue;
            }
            let should_be_used = has_namespace(name)
                || !match (kind, is_qualified) {
                    (NameKind::Function, false) => self.allow_fallback_global_functions,
                    (NameKind::Function, true) => self.allow_fully_qualified_global_functions,
                    (NameKind::Constant, false) => self.allow_fallback_global_constants,
                    (NameKind::Constant, true) => self.allow_fully_qualified_global_constants,
                    (NameKind::Class, _) => self.allow_fully_qualified_global_classes,
                };
            if should_be_used {
                errors.push(found);
            }
        }
        if errors.is_empty() {
            return true;
        }
        let mut added = Vec::new();
        let is_fixed = Cell::new(true);
        f.changeset(|| {
            for found in errors {
                if !self.import(f, &docs, open_tag, found, &imports, &declared, &mut added) {
                    is_fixed.set(false);
                    return;
                }
            }
        });
        is_fixed.get()
    }

    /// The short name of a fully qualified name stands for something else,
    /// and the option for its kind allows the full name then.
    fn collides(&self, declared: &Declared, found: &Found, colliding: Option<&Import>) -> bool {
        let name = &found.reference.name;
        let canonical = without_root(name);
        let unqualified = last_part(canonical);
        let lower = unqualified.to_ascii_lowercase();
        let collides_with_import = colliding.is_some_and(|import| import.full_name != canonical);
        match found.reference.kind {
            NameKind::Class => {
                let is_other = |map: &HashMap<Vec<u8>, Vec<u8>>, written: &[u8]| {
                    map.get(&lower).is_some_and(|full| full != written)
                };
                self.allow_fully_qualified_name_for_colliding_classes
                    && (declared
                        .classes
                        .get(&lower)
                        .is_some_and(|full| without_root(full) != canonical)
                        || is_other(&declared.class_references, name)
                        || collides_with_import)
            }
            NameKind::Function => {
                self.allow_fully_qualified_name_for_colliding_functions
                    && (declared.functions.contains(&lower) || collides_with_import)
            }
            NameKind::Constant => {
                self.allow_fully_qualified_name_for_colliding_constants
                    && (declared.constants.iter().any(|c| c == unqualified) || collides_with_import)
            }
        }
    }

    /// Removes the "\\" of a global name in a file without a namespace.
    fn fix_without_namespace(&self, f: &PhpcsFixer, docs: &Docs, found: &Found) -> bool {
        let reference = &found.reference;
        let name = String::from_utf8_lossy(&reference.name[1..]).into_owned();
        match found.source {
            Source::Annotation(open, node) => fix_doc(f, docs, open, node, &name, true),
            Source::AnnotationConstant(open, node) => {
                let constant = docs.parse(open).map(|doc| doc.tree.node(node).name.clone());
                let name = format!("{name}::{}", constant.unwrap_or_default());
                fix_doc(f, docs, open, node, &name, true)
            }
            _ => {
                f.changeset(|| replace(f, reference, &reference.name[1..]));
                true
            }
        }
    }

    fn required_partial_use(&self, name: &[u8]) -> Option<&PartialUse> {
        let partially = &self.namespaces_required_to_use_partially;
        partially
            .iter()
            .find(|p| is_in_namespace(name, &p.namespace))
    }

    /// Writes the short name, and imports it when no import does yet. False
    /// where Slevomat throws.
    #[allow(clippy::too_many_arguments)]
    fn import(
        &self,
        f: &PhpcsFixer,
        docs: &Docs,
        open_tag: usize,
        found: &Found,
        imports: &Imports,
        declared: &Declared,
        added: &mut Vec<(NameKind, Vec<u8>)>,
    ) -> bool {
        let reference = &found.reference;
        let kind = reference.kind;
        let canonical = without_root(&reference.name);
        let required = self.required_partial_use(canonical);
        let mut full_name = canonical;
        let mut short = last_part(canonical).to_vec();
        let mut suffix: &[u8] = b"";
        if let Some(required) = required {
            full_name = required.namespace.as_bytes();
            short = match required.alias.is_empty() {
                true => last_part(full_name).to_vec(),
                false => required.alias.clone().into_bytes(),
            };
            if canonical != full_name {
                suffix = &canonical[full_name.len()..];
            }
        }
        let mut name = [&short[..], suffix].concat();
        let is_taken = |(other, taken): &(NameKind, Vec<u8>)| {
            *other == kind && last_part(taken).eq_ignore_ascii_case(last_part(full_name))
        };
        let known = imports.at(reference.start);
        let existing = known
            .iter()
            .find(|import| import.kind == kind && import.full_name == full_name);
        if added.iter().any(is_taken)
            || (existing.is_none()
                && (declared.has_other(kind, &name, full_name)
                    || imports.find(reference.start, kind, &name).is_some()))
        {
            return true;
        }
        if let Some(existing) = existing {
            name = [&existing.name[..], suffix].concat();
            // claims the import, so nothing else changes it in this pass
            f.replace(existing.at, f.text(existing.at));
        } else {
            let is_declared = kind == NameKind::Class
                && declared.classes.contains_key(&name.to_ascii_lowercase());
            let import = (kind, full_name.to_vec());
            if !is_declared && !added.contains(&import) {
                let word: &[u8] = match kind {
                    NameKind::Class => b"",
                    NameKind::Function => b"function ",
                    NameKind::Constant => b"const ",
                };
                let alias = match required.filter(|required| !required.alias.is_empty()) {
                    Some(required) => format!(" as {}", required.alias),
                    None => String::new(),
                };
                let place = import_place(f, open_tag, known);
                let line = [f.eol, b"use ", word, full_name, alias.as_bytes(), b";"].concat();
                f.append(place, &line);
                added.push(import);
            }
        }
        let text = String::from_utf8_lossy(&name).into_owned();
        match found.source {
            Source::Annotation(open, node) => fix_doc(f, docs, open, node, &text, false),
            Source::AnnotationConstant(open, node) => {
                let constant = docs.parse(open).map(|doc| doc.tree.node(node).name.clone());
                let text = format!("{text}::{}", constant.unwrap_or_default());
                fix_doc(f, docs, open, node, &text, false)
            }
            _ => {
                replace(f, reference, &name);
                true
            }
        }
    }
}

/// AnnotationHelper::fixAnnotation: writes the doc comment with the node named
/// name, in a changeset of its own or in the one that is open. False where the
/// printer throws.
fn fix_doc(
    f: &PhpcsFixer,
    docs: &Docs,
    open: usize,
    node: NodeId,
    name: &str,
    alone: bool,
) -> bool {
    let Some(doc) = docs.parse(open) else {
        return false;
    };
    let mut tree = doc.tree.clone();
    let fixed = tree.add(doc.tree.node(node).kind, Vec::new());
    tree.node_mut(fixed).name = name.to_string();
    let Some(out) = fix_annotation(&mut tree, doc.root, &doc.toks, &doc.newline, node, fixed)
    else {
        return false;
    };
    match alone {
        true => f.changeset(|| f.change(doc.open, doc.close, out.as_bytes())),
        false => f.change(doc.open, doc.close, out.as_bytes()),
    }
    true
}

fn starts_with_import(name: &[u8], imports: &[Import]) -> bool {
    let rest = |import: &Import| name.strip_prefix(import.name.as_slice());
    imports
        .iter()
        .any(|import| rest(import).is_some_and(|rest| rest.starts_with(b"\\")))
}

/// What the file declares or already refers to, by short name.
struct Declared {
    classes: HashMap<Vec<u8>, Vec<u8>>,
    functions: Vec<Vec<u8>>,
    constants: Vec<Vec<u8>>,
    class_references: HashMap<Vec<u8>, Vec<u8>>,
}

impl Declared {
    fn new<'r>(
        f: &PhpcsFile,
        names: &Names,
        imports: &Imports,
        code: impl Iterator<Item = &'r Reference>,
    ) -> Self {
        let owner = |i: usize| f.bodies(i).next().and_then(|open| f.brace_owner(open));
        let is_in_class = |i: usize| owner(i).is_some_and(|owner| f.is_class_like(owner));
        let full = |at, name: &[u8]| imports.resolve(at, NameKind::Class, name);
        let classes = (0..f.len()).filter(|&i| is_class_keyword(f, i));
        let classes = classes.filter_map(|i| Some((i, declared_name(f, i)?)));
        let functions = (0..f.len()).filter(|&i| names.is_function(i) && !is_in_class(i));
        let constants = (0..f.len()).filter(|&i| {
            names.is_const(i)
                && f.bodies(i)
                    .next()
                    .is_none_or(|_| f.is_keyword(owner(i), b"namespace"))
        });
        let references = code.filter(|r| r.kind == NameKind::Class);
        Declared {
            classes: classes
                .map(|(i, name)| (name.to_ascii_lowercase(), full(i, name)))
                .collect(),
            functions: functions
                .filter_map(|i| Some(declared_name(f, i)?.to_ascii_lowercase()))
                .collect(),
            constants: constants
                .filter_map(|i| f.next(i + 1, |j| f.kind(j) == Kind::Ident))
                .map(|i| f.content(i).to_vec())
                .collect(),
            class_references: references
                .map(|r| (r.name.to_ascii_lowercase(), full(r.start, &r.name)))
                .collect(),
        }
    }

    /// The short name already stands for something else.
    fn has_other(&self, kind: NameKind, short: &[u8], full_name: &[u8]) -> bool {
        let lower = short.to_ascii_lowercase();
        let is_other = |map: &HashMap<Vec<u8>, Vec<u8>>| {
            map.get(&lower)
                .is_some_and(|name| without_root(name) != full_name)
        };
        match kind {
            NameKind::Class => is_other(&self.classes) || is_other(&self.class_references),
            NameKind::Function => self.functions.contains(&lower),
            NameKind::Constant => self.constants.iter().any(|name| name == short),
        }
    }
}

fn declared_name(f: &PhpcsFile, i: usize) -> Option<&[u8]> {
    let name = f.next(i + 1, |j| {
        f.kind(j) == Kind::Ident || f.is_any(j, &[b"(", b"{"])
    })?;
    (f.kind(name) == Kind::Ident).then(|| f.content(name))
}

fn replace(f: &PhpcsFixer, reference: &Reference, name: &[u8]) {
    let (start, end) = (reference.start, reference.end);
    if start == end {
        f.change(start, end, name);
    } else {
        let attribute = content(f, start, end);
        let changed = replace_word(&attribute, &reference.name, name);
        f.change(start, end, &changed);
    }
}

fn replace_word(v: &[u8], word: &[u8], replacement: &[u8]) -> Vec<u8> {
    let is_word = |i: usize| {
        v.get(i)
            .is_none_or(|c| c.is_ascii_alphanumeric() || *c == b'_')
    };
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if i > 0 && v[i..].starts_with(word) && !is_word(i - 1) && !is_word(i + word.len()) {
            out.extend_from_slice(replacement);
            i += word.len();
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}

/// The token to add an import behind.
fn import_place(f: &PhpcsFile, open_tag: usize, imports: &[Import]) -> usize {
    let end_of = |i: usize| f.next(i + 1, |j| f.is(j, b";")).unwrap_or(i);
    if let Some(last) = imports.last() {
        return end_of(last.at);
    }
    let namespace = f.next(open_tag + 1, |i| f.is_keyword(i, b"namespace"));
    if let Some(namespace) = namespace {
        let end = f.next(namespace + 1, |i| f.is_any(i, &[b";", b"{"]));
        return end.unwrap_or(namespace);
    }
    let is_line_break = |i: usize| i < f.len() && f.content(i) == f.eol;
    let mut place = open_tag;
    if !f.content(open_tag).ends_with(f.eol) && is_line_break(open_tag + 1) {
        place += 1;
    }
    let first = f.next_non_space(open_tag + 1);
    if let Some(end) = first.and_then(|first| comment_end(f, first)) {
        let is_header = || {
            let after = f.next_non_space(end + 2).unwrap_or(f.len());
            is_line_break(end + 1) && (end + 2..after).any(is_line_break)
        };
        if f.content(end).ends_with(f.eol) || is_header() {
            place = end;
        }
    }
    f.next_effective(place + 1)
        .filter(|&next| f.is_keyword(next, b"declare"))
        .map_or(place, end_of)
}

/// The last token of the comment that starts at i.
fn comment_end(f: &PhpcsFile, i: usize) -> Option<usize> {
    if f.doc(i) == Some(DocPart::Open) {
        return f.next(i, |j| f.doc(j) == Some(DocPart::Close));
    }
    if f.kind(i) != Kind::Comment {
        return None;
    }
    if !f.orig(i).starts_with(b"/*") {
        return Some(i);
    }
    let after = f.next(i, |j| f.kind(j) != Kind::Comment);
    Some(after.unwrap_or(f.len()) - 1)
}
