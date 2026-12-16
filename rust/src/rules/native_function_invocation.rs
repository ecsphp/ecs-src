use crate::calls::{called, is_global_call, names_global_function, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a leading "\" to calls of functions that PHP compiles specially and drops it
/// from other calls.
pub struct NativeFunctionInvocation;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut slashes = Vec::new();
        for i in called(s, |_| true) {
            let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
            if slash.is_some() == is_compiled(&s.at(i).value) || !is_global_call(s, i) {
                continue;
            }
            match slash {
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
