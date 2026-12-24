use std::collections::HashSet;

use super::slevomat_fully_qualified_class_name_in_annotation::{
    is_simple, is_simple_unofficial, is_type_name,
};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::string_list;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{Imports, NameKind, Names, first_open_tag, namespaces};
use crate::slevomat_phpdoc::{
    Annotation, Docs, ParsedDoc, TokType, doc_closer, is_doc_open, nodes_by_type,
};
use crate::stream::Stream;

/// Removes imports that no code uses, with search_annotations also no
/// annotation.
#[derive(Clone, Default)]
pub struct UnusedUses {
    pub search_annotations: bool,
    pub ignored_annotation_names: Vec<String>,
    pub ignored_annotations: Vec<String>,
}

impl Fixer for UnusedUses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/UnusedUsesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Doc comments can need an import, and tools that read them.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let search = options.get("searchAnnotations").and_then(Value::as_bool);
        Some(Box::new(UnusedUses {
            search_annotations: search.unwrap_or(false),
            ignored_annotation_names: string_list(options, "ignoredAnnotationNames")
                .unwrap_or_default(),
            ignored_annotations: string_list(options, "ignoredAnnotations").unwrap_or_default(),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| self.process(f))
    }
}

impl UnusedUses {
    fn process(&self, f: &PhpcsFixer) {
        let Some(open_tag) = first_open_tag(f) else {
            return;
        };
        let imports = Imports::new(f);
        if imports.groups.is_empty() {
            return;
        }
        let names = Names::new(f);
        let namespaces = namespaces(f);
        let mut references = names.references(open_tag);
        references.extend(names.attribute_references(open_tag));
        let mut used = HashSet::new();
        for reference in references {
            let name = &reference.name;
            let namespace = namespaces.iter().rfind(|&&at| at < reference.start);
            let anchor = *namespace.unwrap_or(&open_tag);
            let group = imports.groups.iter().find(|group| group.anchor == anchor);
            let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
            let kind = if first.len() < name.len() {
                NameKind::Class
            } else {
                reference.kind
            };
            let import = group.and_then(|group| {
                let mut imports = group.imports.iter();
                imports.find(|import| import.kind == kind && kind.is_same(&import.name, first))
            });
            used.extend(import.map(|import| import.at));
        }
        if self.search_annotations {
            let docs = Docs::new(f);
            let mut open = open_tag + 1;
            while open < f.len() {
                if !is_doc_open(f, open) {
                    open += 1;
                    continue;
                }
                let annotations = docs.annotations(open, "");
                let namespace = namespaces.iter().rfind(|&&at| at + 1 < open);
                let anchor = *namespace.unwrap_or(&open_tag);
                let group = imports.groups.iter().find(|group| group.anchor == anchor);
                if let Some(group) = group.filter(|_| !annotations.is_empty())
                    && let Some(doc) = docs.parse(open)
                {
                    let contents = self.annotation_contents(&doc, &annotations);
                    for import in &group.imports {
                        let is_mentioned = || contents.iter().any(|c| mentions(c, &import.name));
                        if import.kind == NameKind::Class && is_mentioned() {
                            used.insert(import.at);
                        }
                    }
                }
                open = doc_closer(f, open) + 1;
            }
        }
        for import in imports.groups.iter().flat_map(|group| &group.imports) {
            if used.contains(&import.at) {
                continue;
            }
            let end = f.next(import.at, |i| f.is(i, b";"));
            let end = end.map_or(f.len() - 1, |end| (end + 1).min(f.len() - 1));
            f.changeset(|| (import.at..=end).for_each(|i| f.clear(i)));
        }
    }

    /// UnusedUsesSniff::getAnnotationsContentsToCheck.
    fn annotation_contents(&self, doc: &ParsedDoc, annotations: &[Annotation]) -> Vec<Vec<u8>> {
        const IGNORED: [&str; 4] = ["@param", "@throws", "@property", "@method"];
        let tree = &doc.tree;
        let mut contents: Vec<Vec<u8>> = Vec::new();
        for a in annotations {
            if self.ignored_annotations.contains(&a.name) || a.is_invalid(tree) {
                continue;
            }
            let value = tree.node(tree.value(a.node));
            if value.kind == "GenericTagValueNode" {
                // the text of the value, each line break as "\n"
                let mut text = Vec::new();
                let end = value.end.map_or(0, |end| end + 1).min(doc.toks.len());
                for t in doc.toks.get(value.start.unwrap_or(0)..end).unwrap_or(&[]) {
                    match t.t {
                        TokType::PhpdocEol => text.push(b'\n'),
                        _ => text.extend_from_slice(t.v.as_bytes()),
                    }
                }
                contents.push(a.name.clone().into_bytes());
                contents.push(text);
                continue;
            }
            for n in nodes_by_type(tree, a.node, "IdentifierTypeNode") {
                let name = &tree.node(n).name;
                if !is_simple(name) && !is_simple_unofficial(name) && is_type_name(name) {
                    contents.push(name.clone().into_bytes());
                }
            }
            for n in nodes_by_type(tree, a.node, "DoctrineAnnotation") {
                let name = &tree.node(n).name;
                if !self.ignored_annotation_names.contains(name) && !IGNORED.contains(&&name[..]) {
                    contents.push(name.clone().into_bytes());
                }
            }
            for n in nodes_by_type(tree, a.node, "ConstFetchNode") {
                contents.push(tree.node(n).class_name.clone().into_bytes());
            }
        }
        contents
    }
}

/// preg_match('~(?<=^|[^a-z\\\\])(name)(?=\s|::|\\\\|\||\[|$)~im', content).
fn mentions(content: &[u8], name: &[u8]) -> bool {
    if name.is_empty() {
        return false;
    }
    let is_letter = |c: u8| c.is_ascii_alphabetic();
    // PCRE folds ASCII letters only
    let is_same = |a: u8, b: u8| a == b || (is_letter(a) && is_letter(b) && a | 0x20 == b | 0x20);
    (0..content.len().saturating_sub(name.len() - 1)).any(|i| {
        let found = &content[i..i + name.len()];
        if !found.iter().zip(name).all(|(&a, &b)| is_same(a, b)) {
            return false;
        }
        if i > 0 && (is_letter(content[i - 1]) || content[i - 1] == b'\\') {
            return false;
        }
        let rest = &content[i + name.len()..];
        rest.is_empty() || rest.starts_with(b"::") || b" \t\n\x0b\x0c\r\\|[".contains(&rest[0])
    })
}
