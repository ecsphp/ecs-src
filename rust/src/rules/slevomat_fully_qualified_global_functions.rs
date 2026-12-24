use crate::calls::{called, is_namespace_operator, punct, refers_to_function, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::string_list;
use crate::stream::Stream;

/// Adds a leading "\" to calls of global functions in a namespace: to the
/// included ones when there are any, and to none of the excluded ones.
#[derive(Clone, Default)]
pub struct FullyQualifiedGlobalFunctions {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// Includes the functions that PHP compiles to opcodes.
    pub include_special: bool,
}

/// FunctionHelper::SPECIAL_FUNCTIONS.
const SPECIAL_FUNCTIONS: &[&str] = &[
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

impl Fixer for FullyQualifiedGlobalFunctions {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/FullyQualifiedGlobalFunctionsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        if let Some(names) = string_list(options, "include") {
            rule.include = names;
        }
        if let Some(names) = string_list(options, "exclude") {
            rule.exclude = names;
        }
        if let Some(v) = options
            .get("includeSpecialFunctions")
            .and_then(Value::as_bool)
        {
            rule.include_special = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let has_namespace = (0..s.len())
            .any(|i| s.is_keyword(Some(i), b"namespace") && !is_namespace_operator(s, i));
        let opens_group =
            |i: usize| s.is_punct(Some(i), b"{") && s.is_punct(s.prev_meaningful(i), b"\\");
        if !has_namespace || (0..s.len()).any(opens_group) {
            return false;
        }
        // "\eval()" is an error, and "\exit()" before PHP 8.4
        let is_function = |name: &[u8]| {
            !matches!(
                name.to_ascii_lowercase().as_slice(),
                b"eval" | b"exit" | b"die"
            )
        };
        let mut calls = called(s, is_function);
        calls.retain(|&i| !s.is_punct(s.prev_meaningful(i), b"\\") && refers_to_function(s, i));
        let mut include: Vec<String> = self.include.iter().map(|n| go_lower(n)).collect();
        if self.include_special {
            include.extend(SPECIAL_FUNCTIONS.iter().map(|n| n.to_string()));
        }
        let exclude: Vec<String> = self.exclude.iter().map(|n| go_lower(n)).collect();
        calls.retain(|&i| {
            let name = go_lower(&String::from_utf8_lossy(&s.at(i).value));
            (include.is_empty() || include.contains(&name)) && !exclude.contains(&name)
        });
        for &i in calls.iter().rev() {
            s.insert_at(i, punct(b"\\"));
        }
        if !calls.is_empty() {
            relex(s);
        }
        !calls.is_empty()
    }
}

/// Go's strings.ToLower.
fn go_lower(name: &str) -> String {
    name.to_lowercase()
}
