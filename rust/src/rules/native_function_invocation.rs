use std::collections::HashSet;
use std::sync::LazyLock;

use crate::calls::{called, is_global_call, names_global_function, punct, scopes};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a leading "\" to calls of functions that PHP compiles specially and drops it
/// from other calls.
#[derive(Clone)]
pub struct NativeFunctionInvocation {
    /// Lowercase names that get no "\"
    pub exclude: Vec<String>,
    /// None for the default, the set "@compiler_optimized"
    pub include: Option<Include>,
    /// The scope "namespaced": only calls in a namespace get a "\"
    pub namespaced: bool,
    /// Drops the "\" of the other calls
    pub strict: bool,
}

#[derive(Clone, Default)]
pub struct Include {
    pub all: bool,
    pub internal: bool,
    pub compiler_optimized: bool,
    /// Lowercase
    pub names: Vec<String>,
}

impl Default for NativeFunctionInvocation {
    fn default() -> Self {
        NativeFunctionInvocation {
            exclude: Vec::new(),
            include: None,
            namespaced: false,
            strict: true,
        }
    }
}

/// The strings of the list at key, in lowercase.
fn lowercase_list(options: &Value, key: &str) -> Option<Vec<String>> {
    let list = options.get(key)?.as_array()?;
    let names = list.iter().filter_map(Value::as_str);
    Some(names.map(str::to_ascii_lowercase).collect())
}

impl Fixer for NativeFunctionInvocation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NativeFunctionInvocationFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(exclude) = lowercase_list(options, "exclude") {
            f.exclude = exclude;
        }
        if let Some(list) = options.get("include").and_then(Value::as_array) {
            let mut include = Include::default();
            for name in list.iter().filter_map(Value::as_str) {
                match name {
                    "@all" => include.all = true,
                    "@internal" => include.internal = true,
                    "@compiler_optimized" => include.compiler_optimized = true,
                    _ => include.names.push(name.to_ascii_lowercase()),
                }
            }
            f.include = Some(include);
        }
        if let Some(scope) = options.get("scope").and_then(Value::as_str) {
            f.namespaced = scope == "namespaced";
        }
        if let Some(strict) = options.get("strict").and_then(Value::as_bool) {
            f.strict = strict;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let namespaces = if self.namespaced {
            scopes(s)
        } else {
            Vec::new()
        };
        let mut slashes = Vec::new();
        // keywords, but for "\exit()", which PHP-CS-Fixer reads as a name
        let is_construct = |name: &[u8]| {
            [&b"exit"[..], b"die", b"eval"]
                .iter()
                .any(|c| name.eq_ignore_ascii_case(c))
        };
        for i in called(s, |_| true) {
            let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
            if slash.is_none() && is_construct(&s.at(i).value) {
                continue;
            }
            let mut is_included = self.is_included(&s.at(i).value);
            if self.namespaced {
                let Some(scope) = namespaces.iter().find(|n| n.start <= i && i < n.end) else {
                    continue;
                };
                is_included &= !scope.is_global;
            }
            if slash.is_some() == is_included || !is_global_call(s, i) {
                continue;
            }
            match slash {
                Some(_) if !self.strict => {}
                // without it, an import or a function of the file would be called
                Some(slash) if !names_global_function(s, i) || is_part_of_name(s, slash - 1) => {}
                Some(slash) => slashes.push((slash, true)),
                None => slashes.push((i, false)),
            }
        }
        for &(i, is_removed) in slashes.iter().rev() {
            if is_removed {
                s.remove_and_merge_space(i);
            } else {
                s.insert_at(i, punct(b"\\"));
            }
        }
        !slashes.is_empty()
    }
}

impl NativeFunctionInvocation {
    /// The function gets a leading "\".
    fn is_included(&self, function: &[u8]) -> bool {
        let Some(include) = &self.include else {
            return (self.exclude.is_empty() || !self.is_excluded(function))
                && is_compiled(function);
        };
        let name = function.to_ascii_lowercase();
        if self.is_excluded(function) {
            return false;
        }
        if include.all || include.names.iter().any(|n| n.as_bytes() == name) {
            return true;
        }
        if include.internal {
            return INTERNAL.contains(name.as_slice());
        }
        include.compiler_optimized && is_compiled(function)
    }

    fn is_excluded(&self, function: &[u8]) -> bool {
        let is_function = |name: &String| function.eq_ignore_ascii_case(name.as_bytes());
        self.exclude.iter().any(is_function)
    }
}

/// The set "@internal"
static INTERNAL: LazyLock<HashSet<&[u8]>> = LazyLock::new(|| {
    let names = include_str!("../php_internal_functions.txt");
    names.lines().map(str::as_bytes).collect()
});

/// The keyword at i starts a name like "List\foo".
pub(super) fn is_part_of_name(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Keyword && s.is_punct(Some(i + 1), b"\\")
}

fn is_compiled(function: &[u8]) -> bool {
    COMPILED
        .iter()
        .any(|name| function.eq_ignore_ascii_case(name.as_bytes()))
}

/// The set "@compiler_optimized"
const COMPILED: &[&str] = &[
    "array_key_exists",
    "array_slice",
    "assert",
    "boolval",
    "call_user_func",
    "call_user_func_array",
    "chr",
    "constant",
    "count",
    "define",
    "defined",
    "dirname",
    "doubleval",
    "extension_loaded",
    "floatval",
    "func_get_args",
    "func_num_args",
    "function_exists",
    "get_called_class",
    "get_class",
    "gettype",
    "in_array",
    "ini_get",
    "intval",
    "is_array",
    "is_bool",
    "is_callable",
    "is_double",
    "is_float",
    "is_int",
    "is_integer",
    "is_long",
    "is_null",
    "is_object",
    "is_real",
    "is_resource",
    "is_scalar",
    "is_string",
    "ord",
    "sizeof",
    "sprintf",
    "strlen",
    "strval",
];
