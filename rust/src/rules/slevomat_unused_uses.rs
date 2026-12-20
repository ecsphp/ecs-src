use std::collections::HashSet;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{Imports, NameKind, Names, first_open_tag, namespaces};
use crate::stream::Stream;

/// Removes imports that no code uses.
pub struct UnusedUses;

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

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, process)
    }
}

fn process(f: &PhpcsFixer) {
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
    for import in imports.groups.iter().flat_map(|group| &group.imports) {
        if used.contains(&import.at) {
            continue;
        }
        let end = f.next(import.at, |i| f.is(i, b";"));
        let end = end.map_or(f.len() - 1, |end| (end + 1).min(f.len() - 1));
        f.changeset(|| (import.at..=end).for_each(|i| f.clear(i)));
    }
}
