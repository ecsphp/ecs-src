use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::imports::{Import, Imports, namespaces};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the imports of names in the same namespace.
pub struct UseFromSameNamespace;

impl Fixer for UseFromSameNamespace {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\UseFromSameNamespaceSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/UseFromSameNamespaceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !(0..s.len()).any(|i| s.is_keyword(Some(i), b"use")) {
            return false;
        }
        let namespaces = namespaces(s);
        let imports = Imports::find(s).parse(s);
        let mut statements: Vec<(usize, usize)> = imports
            .chunk_by(|a, b| a.start == b.start)
            .filter(|names| {
                names.iter().all(|import| {
                    namespaces
                        .iter()
                        .rfind(|namespace| namespace.start < import.start)
                        .is_some_and(|namespace| {
                            import.is_in(namespace)
                                || namespace.name().is_empty() && is_global(s, import)
                        })
                })
            })
            .map(|names| (names[0].start, names[0].end))
            .collect();
        // a group stays whole
        statements.retain(|&(start, end)| {
            s.is_punct(Some(end), b";") && !(start..end).any(|i| s.is_punct(Some(i), b"{"))
        });
        for &(start, end) in &statements {
            (start..=end).for_each(|i| s.clear(i));
            // and the rest of its last line
            if end + 1 < s.len() && s.kind(end + 1) == Kind::Whitespace {
                let v = &s.at(end + 1).value;
                let line = v
                    .iter()
                    .position(|&c| c == b'\n')
                    .map_or(v.len(), |p| p + 1);
                let rest = v[line..].to_vec();
                s.set_value(end + 1, rest);
            }
        }
        if !statements.is_empty() {
            relex(s);
        }
        !statements.is_empty()
    }
}

/// "use Foo;" does nothing without a namespace.
fn is_global(s: &Stream, import: &Import) -> bool {
    let name = import.full_name();
    let name = name.strip_prefix(b"\\").unwrap_or(name);
    !name.contains(&b'\\') && !(import.start..import.end).any(|i| s.is_keyword(Some(i), b"as"))
}
