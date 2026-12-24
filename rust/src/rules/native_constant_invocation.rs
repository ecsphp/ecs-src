use super::native_function_invocation::is_part_of_name;
use crate::calls::{is_name, punct, scopes};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::imports::Imports;
use crate::native_constants::NATIVE_CONSTANTS;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a leading "\" to constants of PHP and drops it from other ones.
#[derive(Clone)]
pub struct NativeConstantInvocation {
    pub fix_built_in: bool,
    /// More constants that get the "\".
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// Only in the namespaces with a name.
    pub namespaced: bool,
    /// Drops the "\" of the other constants.
    pub strict: bool,
}

impl Default for NativeConstantInvocation {
    fn default() -> Self {
        NativeConstantInvocation {
            fix_built_in: true,
            include: Vec::new(),
            exclude: ["null", "false", "true"].map(str::to_string).to_vec(),
            namespaced: false,
            strict: true,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names = |key: &str| {
            let list = options.get(key)?.as_array()?.iter();
            Some(list.filter_map(Value::as_str).map(str::to_string).collect())
        };
        let mut f = self.clone();
        if let Some(v) = options.get("fix_built_in").and_then(Value::as_bool) {
            f.fix_built_in = v;
        }
        if let Some(include) = names("include") {
            f.include = include;
        }
        if let Some(exclude) = names("exclude") {
            f.exclude = exclude;
        }
        if let Some(scope) = options.get("scope").and_then(Value::as_str) {
            f.namespaced = scope == "namespaced";
        }
        if let Some(v) = options.get("strict").and_then(Value::as_bool) {
            f.strict = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let names: Vec<(usize, Option<usize>)> = (0..s.len())
            .filter(|&i| s.kind(i) == Kind::Ident)
            .filter_map(|i| {
                let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
                let is_fixed = if self.is_listed(&s.at(i).value) {
                    slash.is_none()
                } else {
                    slash.is_some() && self.strict
                };
                is_fixed.then_some((i, slash))
            })
            .collect();
        if names.is_empty() {
            return false;
        }
        let namespaces = if self.namespaced {
            scopes(s)
        } else {
            Vec::new()
        };
        let in_scope = |i: usize| {
            let mut named = namespaces.iter().filter(|scope| !scope.is_global);
            !self.namespaced || named.any(|scope| scope.start < i && i <= scope.end)
        };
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
            if is_qualified
                || !in_scope(i)
                || !imports.is_constant_invocation(s, i)
                || is_taken()
            {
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

impl NativeConstantInvocation {
    /// The constant is one that gets the "\".
    fn is_listed(&self, name: &[u8]) -> bool {
        let is = |listed: &String| listed.as_bytes() == name;
        let lower = name.to_ascii_lowercase();
        if matches!(lower.as_slice(), b"null" | b"false" | b"true") {
            // these are told apart without their case
            let is = |listed: &String| listed.to_lowercase().as_bytes() == lower;
            return (self.fix_built_in || self.include.iter().any(is))
                && !self.exclude.iter().any(is);
        }
        (self.include.iter().any(is) || (self.fix_built_in && is_native(name)))
            && !self.exclude.iter().any(is)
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
