use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::{Import, Imports, Namespace, namespaces};
use crate::stream::Stream;

/// Removes imports that nothing uses, and imports from the current namespace.
pub struct NoUnusedImports;

impl Fixer for NoUnusedImports {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\NoUnusedImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/NoUnusedImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !has_useless_import(s) {
            return false;
        }
        s.fold_tag_space();
        let imports = Imports::find(s);
        let all = imports.parse(s);
        for namespace in namespaces(s) {
            let current = in_namespace(&all, &namespace);
            for import in &current {
                if !imports.is_used(s, &namespace, import, &current) {
                    imports.remove(s, import, false);
                }
            }
            for import in current.iter().filter(|import| import.is_in(&namespace)) {
                imports.remove(s, import, false);
            }
        }
        s.clear_empty_tokens();
        s.unfold_tag_space();
        true
    }
}

fn has_useless_import(s: &Stream) -> bool {
    let imports = Imports::find(s);
    let all = imports.parse(s);
    !all.is_empty()
        && namespaces(s).iter().any(|namespace| {
            let current = in_namespace(&all, namespace);
            current.iter().any(|import| {
                import.is_in(namespace) || !imports.is_used(s, namespace, import, &current)
            })
        })
}

fn in_namespace<'a>(all: &'a [Import], namespace: &Namespace) -> Vec<&'a Import> {
    all.iter()
        .filter(|import| import.start >= namespace.start && import.end <= namespace.end)
        .collect()
}
