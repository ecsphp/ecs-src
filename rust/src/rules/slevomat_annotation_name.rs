use std::ops::Range;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpdoc_parser::tag_names;
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::Kind;

use super::slevomat_long_type_hints::rewrite_docs;

const STANDARD: &[&str] = &[
    "api",
    "author",
    "category",
    "copyright",
    "deprecated",
    "example",
    "filesource",
    "global",
    "ignore",
    "inheritDoc",
    "internal",
    "license",
    "link",
    "method",
    "package",
    "param",
    "property",
    "property-read",
    "property-write",
    "return",
    "see",
    "since",
    "source",
    "subpackage",
    "throws",
    "todo",
    "uses",
    "used-by",
    "var",
    "version",
];

const PHPUNIT: &[&str] = &[
    "author",
    "after",
    "afterClass",
    "backupGlobals",
    "backupStaticAttributes",
    "before",
    "beforeClass",
    "codeCoverageIgnore",
    "codeCoverageIgnoreStart",
    "codeCoverageIgnoreEnd",
    "covers",
    "coversDefaultClass",
    "coversNothing",
    "dataProvider",
    "depends",
    "doesNotPerformAssertions",
    "group",
    "large",
    "medium",
    "preserveGlobalState",
    "requires",
    "runTestsInSeparateProcesses",
    "runInSeparateProcess",
    "small",
    "test",
    "testdox",
    "testWith",
    "ticket",
    "uses",
];

/// Also known with "psalm-" and "phpstan-" in front.
const STATIC_ANALYSIS: &[&str] = &[
    "api",
    "allow-private-mutation",
    "assert",
    "assert-if-true",
    "assert-if-false",
    "consistent-constructor",
    "consistent-templates",
    "extends",
    "external-mutation-free",
    "implements",
    "mixin",
    "ignore-falsable-return",
    "ignore-nullable-return",
    "ignore-var",
    "ignore-variable-method",
    "ignore-variable-property",
    "immutable",
    "import-type",
    "internal",
    "method",
    "mutation-free",
    "no-named-arguments",
    "param",
    "param-out",
    "property",
    "property-read",
    "property-write",
    "psalm-check-type",
    "psalm-check-type-exact",
    "psalm-suppress",
    "psalm-trace",
    "pure",
    "readonly",
    "readonly-allow-private-mutation",
    "require-extends",
    "require-implements",
    "return",
    "seal-properties",
    "self-out",
    "template",
    "template-covariant",
    "template-extends",
    "template-implements",
    "template-use",
    "this-out",
    "type",
    "var",
    "yield",
];

/// Fixes the case of annotations: "@Return" -> "@return".
pub struct AnnotationName;

impl Fixer for AnnotationName {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/AnnotationNameSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut imports = None;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || wrong_names(&s.at(i).value).is_empty() {
                continue;
            }
            let names = imports.get_or_insert_with(|| imported_names(s));
            if (0..i).any(|j| s.is_keyword(Some(j), b"namespace")) {
                // Slevomat takes every name for a class of the namespace
                continue;
            }
            let mut v = s.at(i).value.to_vec();
            for tag in tag_names(&v) {
                let is_class = names.iter().any(|(full, short)| {
                    short.eq_ignore_ascii_case(&v[tag.start + 1..tag.end])
                        && full.as_slice() != &v[tag.start + 1..tag.end]
                });
                if let Some(name) = correct(&v[tag.clone()]).filter(|_| !is_class) {
                    changed |= v[tag.clone()] != name;
                    v[tag].copy_from_slice(&name);
                }
            }
            s.set_value(i, v);
        }
        changed
            | rewrite_docs(
                s,
                |v| first_inline(v).is_some(),
                |v| {
                    let (at, name) = first_inline(v)?;
                    Some([&v[..at.start], &name, &v[at.end..]].concat())
                },
            )
    }
}

fn imported_names(s: &Stream) -> Vec<(Vec<u8>, Vec<u8>)> {
    let symbols = Symbols::new(s);
    let imports = symbols
        .scopes
        .iter()
        .flat_map(|scope| symbols.class_imports(scope));
    imports.map(|import| (import.full, import.short)).collect()
}

/// The names after an "@" in the wrong case, and the right ones.
fn wrong_names(v: &[u8]) -> Vec<(Range<usize>, Vec<u8>)> {
    let mut names = Vec::new();
    for start in (0..v.len()).filter(|&i| v[i] == b'@') {
        let is_name = |c: &&u8| c.is_ascii_alphabetic() || **c == b'-';
        let end = start + 1 + v[start + 1..].iter().take_while(is_name).count();
        if let Some(name) = correct(&v[start..end]).filter(|name| *name != v[start..end]) {
            names.push((start..end, name));
        }
    }
    names
}

/// The first wrong name in "{@name}".
fn first_inline(v: &[u8]) -> Option<(Range<usize>, Vec<u8>)> {
    let is_inline =
        |at: &Range<usize>| v[..at.start].ends_with(b"{") && v[at.end..].starts_with(b"}");
    wrong_names(v).into_iter().find(|(at, _)| is_inline(at))
}

/// The annotation that differs from the name only in case.
fn correct(name: &[u8]) -> Option<Vec<u8>> {
    let name = name.strip_prefix(b"@")?;
    let find = |list: &[&'static str], name: &[u8]| {
        let mut known = list.iter().map(|known| known.as_bytes());
        known.find(|known| known.eq_ignore_ascii_case(name))
    };
    let lists = [STANDARD, PHPUNIT, STATIC_ANALYSIS];
    if let Some(known) = lists.iter().find_map(|list| find(list, name)) {
        return Some([b"@", known].concat());
    }
    let dash = name.iter().position(|&c| c == b'-')?;
    let prefix = name[..=dash].to_ascii_lowercase();
    let is_tool = matches!(prefix.as_slice(), b"psalm-" | b"phpstan-");
    let known = find(STATIC_ANALYSIS, &name[dash + 1..])
        .filter(|known| is_tool && !known.starts_with(b"psalm"))?;
    Some([b"@", prefix.as_slice(), known].concat())
}
