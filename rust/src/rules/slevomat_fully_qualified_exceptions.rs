use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{Imports, NameKind, Names, first_open_tag, has_namespace, namespaces};
use crate::stream::Stream;

/// Writes exceptions, errors and Throwable with their full name.
pub struct FullyQualifiedExceptions;

impl Fixer for FullyQualifiedExceptions {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/FullyQualifiedExceptionsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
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
    let first_namespace = namespaces(f).first().copied();
    for reference in Names::new(f).references(open_tag) {
        let (name, at) = (&reference.name, reference.start);
        // the sniff puts the name in the place of the string
        if name.starts_with(b"\\") || reference.in_string {
            continue;
        }
        let import = imports.find(at, reference.kind, name);
        let full_name = import.map_or(name, |import| &import.full_name);
        let is_global = !has_namespace(full_name)
            && (import.is_some() || first_namespace.is_none_or(|first| first > at));
        if full_name.ends_with(b"Exception")
            || full_name == b"Throwable"
            || (full_name.ends_with(b"Error") && is_global)
        {
            let resolved = imports.resolve(at, NameKind::Class, name);
            f.changeset(|| f.change(at, reference.end, &resolved));
        }
    }
}
