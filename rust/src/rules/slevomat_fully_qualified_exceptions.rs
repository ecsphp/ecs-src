use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::string_list;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{
    Imports, NameKind, Names, first_open_tag, has_namespace, namespace_name, namespaces,
};
use crate::stream::Stream;

/// Writes exceptions, errors and Throwable with their full name, the special
/// names too, but not the ignored ones.
#[derive(Clone, Default)]
pub struct FullyQualifiedExceptions {
    pub special: Vec<String>,
    pub ignored: Vec<String>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        if let Some(names) = string_list(options, "specialExceptionNames") {
            rule.special = names;
        }
        if let Some(names) = string_list(options, "ignoredNames") {
            rule.ignored = names;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| self.process(f))
    }
}

impl FullyQualifiedExceptions {
    fn process(&self, f: &PhpcsFixer) {
        let Some(open_tag) = first_open_tag(f) else {
            return;
        };
        let imports = Imports::new(f);
        let namespaces = namespaces(f);
        let first_namespace = namespaces.first().copied();
        let lists = |names: &[String], name: &[u8]| names.iter().any(|n| n.as_bytes() == name);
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
            // the name in its namespace, when nothing imports it
            let mut canonical = full_name.clone();
            if import.is_none()
                && let Some(&namespace) = namespaces.iter().rev().find(|&&n| n < at)
            {
                canonical = [&namespace_name(f, namespace), &b"\\"[..], name].concat();
            }
            if lists(&self.ignored, &canonical) {
                continue;
            }
            if full_name.ends_with(b"Exception")
                || full_name == b"Throwable"
                || (full_name.ends_with(b"Error") && is_global)
                || lists(&self.special, &canonical)
            {
                let resolved = imports.resolve(at, NameKind::Class, name);
                f.changeset(|| f.change(at, reference.end, &resolved));
            }
        }
    }
}
