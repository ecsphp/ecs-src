use std::cell::Cell;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::option_values::string_list;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::NameKind;
use crate::slevomat_phpdoc::{Docs, is_doc_open, nodes_by_type};
use crate::stream::Stream;

/// Writes the class and constant names in annotations fully qualified, but for
/// the ignored annotations.
#[derive(Clone, Default)]
pub struct FullyQualifiedClassNameInAnnotation {
    pub ignored_annotation_names: Vec<String>,
}

impl Fixer for FullyQualifiedClassNameInAnnotation {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/FullyQualifiedClassNameInAnnotationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    /// FullyQualifiedStrictTypes shortens these names again.
    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names = string_list(options, "ignoredAnnotationNames");
        Some(Box::new(FullyQualifiedClassNameInAnnotation {
            ignored_annotation_names: names.unwrap_or_default(),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let src = s.render();
        let aborted = Cell::new(false);
        let changed = fix_file(s, |f| {
            if aborted.get() {
                return;
            }
            let d = Docs::new(f);
            for open in 0..f.len() {
                if is_doc_open(f, open) && !aborted.get() && !self.process(f, &d, open) {
                    aborted.set(true);
                }
            }
        });
        if aborted.get() && changed {
            s.replace_range(0, s.len() - 1, lex(&src));
            return false;
        }
        changed
    }
}

impl FullyQualifiedClassNameInAnnotation {
    /// Fixes one doc comment; false where Slevomat throws.
    fn process(&self, f: &PhpcsFixer, d: &Docs, open: usize) -> bool {
        let Some(p) = d.parse(open) else {
            return true;
        };
        let tree = &p.tree;
        for a in &p.annotations {
            if self.ignored_annotation_names.contains(&a.name) {
                continue;
            }
            for n in nodes_by_type(tree, a.node, "IdentifierTypeNode") {
                let name = &tree.node(n).name;
                let lower = name.to_ascii_lowercase();
                if is_simple(&lower)
                    || is_simple_unofficial(&lower)
                    || !is_type_name(name)
                    || d.is_type_defined_in_annotation(open, name)
                {
                    continue;
                }
                let fq = resolve_class_name(d, name, open);
                if fq == *name {
                    continue;
                }
                if !d.fix(f, open, n, &fq) {
                    return false;
                }
            }
            for n in nodes_by_type(tree, a.node, "ConstFetchNode") {
                let node = tree.node(n);
                let is_class_constant = !node.class_name.is_empty();
                let name = if is_class_constant {
                    &node.class_name
                } else {
                    &node.name
                };
                if name == "self" {
                    continue;
                }
                let fq = if is_class_constant {
                    resolve_class_name(d, name, open)
                } else {
                    d.resolve_constant_name(name, open)
                };
                if fq == *name {
                    continue;
                }
                let replacement = if is_class_constant {
                    format!("{fq}::{}", node.name)
                } else {
                    fq
                };
                if !d.fix(f, open, n, &replacement) {
                    return false;
                }
            }
        }
        true
    }
}

/// NamespaceHelper::resolveClassName.
fn resolve_class_name(d: &Docs, name: &str, pointer: usize) -> String {
    if name.starts_with('\\') {
        return name.to_string();
    }
    let imports = d.imports();
    if let Some(import) = imports.find(pointer, NameKind::Class, name.as_bytes()) {
        return format!("\\{}", String::from_utf8_lossy(&import.full_name));
    }
    if let Some((first, rest)) = name.split_once('\\')
        && let Some(import) = imports.find(pointer, NameKind::Class, first.as_bytes())
    {
        return format!("\\{}\\{rest}", String::from_utf8_lossy(&import.full_name));
    }
    d.namespaced(name, pointer)
}

const SIMPLE: [&str; 13] = [
    "int", "integer", "false", "float", "string", "bool", "boolean", "callable", "self", "array",
    "iterable", "void", "never",
];

const SIMPLE_UNOFFICIAL: [&str; 24] = [
    "null",
    "mixed",
    "scalar",
    "numeric",
    "true",
    "object",
    "resource",
    "static",
    "$this",
    "array-key",
    "list",
    "non-empty-array",
    "non-empty-list",
    "empty",
    "positive-int",
    "non-positive-int",
    "negative-int",
    "non-negative-int",
    "literal-int",
    "int-mask",
    "min",
    "max",
    "callable-array",
    "callable-string",
];

/// TypeHintHelper::isSimpleTypeHint.
pub fn is_simple(lower: &str) -> bool {
    SIMPLE.contains(&lower)
}

/// TypeHintHelper::isSimpleUnofficialTypeHints.
pub fn is_simple_unofficial(lower: &str) -> bool {
    SIMPLE_UNOFFICIAL.contains(&lower) || lower.ends_with("-string")
}

/// TypeHelper::isTypeName: backslash separated PHP names, optionally fully
/// qualified.
pub fn is_type_name(name: &str) -> bool {
    let name = name.strip_prefix('\\').unwrap_or(name);
    name.split('\\').all(|part| {
        let bytes = part.as_bytes();
        !bytes.is_empty()
            && !bytes[0].is_ascii_digit()
            && bytes
                .iter()
                .all(|&c| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x7f)
    })
}
