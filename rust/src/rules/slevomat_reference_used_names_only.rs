use std::collections::HashMap;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{
    Import, Imports, NameKind, Names, Reference, content, first_open_tag, has_namespace,
    is_class_keyword, last_part, namespaces, without_root,
};
use crate::stream::Stream;
use crate::token::Kind;

/// Imports names that are written in full.
pub struct ReferenceUsedNamesOnly;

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

    fn fix(&self, s: &mut Stream) -> bool {
        s.tokens().iter().any(|t| t.is(Kind::Punct, b"\\")) && fix_file(s, process)
    }
}

fn process(f: &PhpcsFixer) {
    let Some(open_tag) = first_open_tag(f) else {
        return;
    };
    let has_no_namespace = namespaces(f).is_empty();
    let names = Names::new(f);
    let imports = Imports::new(f);
    let code = names.references(open_tag);
    let attributes = names.attribute_references(open_tag);
    let declared = Declared::new(f, &names, &imports, &code);
    let mut qualified = Vec::new();
    for reference in code.iter().chain(&attributes) {
        let name = &reference.name;
        let short = last_part(name).to_ascii_lowercase();
        let is_constant = matches!(short.as_slice(), b"true" | b"false" | b"null");
        let is_qualified = name.starts_with(b"\\")
            || (has_no_namespace
                && has_namespace(name)
                && !starts_with_import(name, imports.at(reference.start)));
        // the sniff puts the name in the place of the string
        if is_constant || !is_qualified || reference.in_string {
            continue;
        }
        if has_no_namespace && !has_namespace(name) {
            f.changeset(|| replace(f, reference, &name[1..]));
        } else {
            qualified.push(reference);
        }
    }
    if qualified.is_empty() {
        return;
    }
    let mut added = Vec::new();
    f.changeset(|| {
        for reference in qualified {
            import(f, open_tag, reference, &imports, &declared, &mut added);
        }
    });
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
    fn new(f: &PhpcsFile, names: &Names, imports: &Imports, code: &[Reference]) -> Self {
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
        let references = code.iter().filter(|r| r.kind == NameKind::Class);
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

/// Writes the short name, and imports it when no import does yet.
fn import(
    f: &PhpcsFixer,
    open_tag: usize,
    reference: &Reference,
    imports: &Imports,
    declared: &Declared,
    added: &mut Vec<(NameKind, Vec<u8>)>,
) {
    let kind = reference.kind;
    let full_name = without_root(&reference.name);
    let short = last_part(full_name);
    let is_taken = |(other, name): &(NameKind, Vec<u8>)| {
        *other == kind && last_part(name).eq_ignore_ascii_case(short) && name != full_name
    };
    let known = imports.at(reference.start);
    let existing = known
        .iter()
        .find(|import| import.kind == kind && import.full_name == full_name);
    if added.iter().any(is_taken)
        || (existing.is_none()
            && (declared.has_other(kind, short, full_name)
                || imports.find(reference.start, kind, short).is_some()))
    {
        return;
    }
    let mut name = short;
    if let Some(existing) = existing {
        name = &existing.name;
        // claims the import, so nothing else changes it in this pass
        f.replace(existing.at, f.text(existing.at));
    } else {
        let is_declared =
            kind == NameKind::Class && declared.classes.contains_key(&short.to_ascii_lowercase());
        let import = (kind, full_name.to_vec());
        if !is_declared && !added.contains(&import) {
            let word: &[u8] = match kind {
                NameKind::Class => b"",
                NameKind::Function => b"function ",
                NameKind::Constant => b"const ",
            };
            let place = import_place(f, open_tag, known);
            f.append(place, &[f.eol, b"use ", word, full_name, b";"].concat());
            added.push(import);
        }
    }
    replace(f, reference, name);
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
