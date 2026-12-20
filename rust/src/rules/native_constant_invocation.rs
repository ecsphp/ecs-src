use super::native_function_invocation::is_part_of_name;
use crate::calls::{is_name, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::Imports;
use crate::native_constants::NATIVE_CONSTANTS;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a leading "\" to constants of PHP and drops it from other ones.
pub struct NativeConstantInvocation;

impl Fixer for NativeConstantInvocation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ConstantNotation/NativeConstantInvocationFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let names: Vec<(usize, Option<usize>)> = (0..s.len())
            .filter(|&i| s.kind(i) == Kind::Ident)
            .filter_map(|i| {
                let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
                (slash.is_some() != is_native(&s.at(i).value)).then_some((i, slash))
            })
            .collect();
        if names.is_empty() {
            return false;
        }
        let imports = Imports::find(s);
        let imported = imports.parse(s);
        let mut changed = false;
        for (i, slash) in names.into_iter().rev() {
            let name = &s.at(i).value;
            let is_qualified = slash
                .and_then(|slash| s.prev_meaningful(slash))
                .is_some_and(|p| is_name(s, p) || is_part_of_name(s, p));
            // the name alone is another constant
            let is_taken = || {
                imported
                    .iter()
                    .any(|import| import.constant() == Some(name))
                    || is_declared(s, name)
            };
            if is_qualified || !imports.is_constant_invocation(s, i) || is_taken() {
                continue;
            }
            if let Some(slash) = slash {
                s.remove_and_merge_space(slash);
            } else {
                s.insert_at(i, punct(b"\\"));
            }
            changed = true;
        }
        changed
    }
}

fn is_native(name: &[u8]) -> bool {
    NATIVE_CONSTANTS
        .binary_search_by(|native| native.as_bytes().cmp(name))
        .is_ok()
}

/// The file has a "const NAME =" outside of classes.
pub(super) fn is_declared(s: &Stream, name: &[u8]) -> bool {
    (0..s.len()).any(|i| {
        s.at(i).value == name
            && s.is_punct(s.next_meaningful(i), b"=")
            && !s.in_class_like_body(i)
            && (0..i)
                .rev()
                .find(|&j| {
                    s.is_keyword(Some(j), b"const") || s.is_any_punct(Some(j), &[b";", b"{", b"}"])
                })
                .is_some_and(|j| s.is_keyword(Some(j), b"const"))
    })
}
