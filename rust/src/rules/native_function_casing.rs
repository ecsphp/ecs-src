use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases calls to common native functions: "StrLen($x)" -> "strlen($x)".
pub struct NativeFunctionCasing;

impl Fixer for NativeFunctionCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\NativeFunctionCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/NativeFunctionCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Ident || !t.value.iter().any(u8::is_ascii_uppercase) {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            if FUNCTIONS.iter().any(|name| name.as_bytes() == lower) && is_global_call(s, i) {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// FunctionsAnalyzer::isGlobalFunctionCall, without the functions the file
/// declares or imports.
fn is_global_call(s: &Stream, i: usize) -> bool {
    let Some(open) = s
        .next_non_whitespace(i)
        .filter(|&n| s.is_punct(Some(n), b"("))
    else {
        return false;
    };
    let mut prev = s.prev_meaningful(i);
    let is_qualified = s.is_punct(prev, b"\\");
    if is_qualified {
        prev = prev.and_then(|p| s.prev_meaningful(p));
    }
    if let Some(p) = prev {
        let t = s.at(p);
        let is_other = match t.kind {
            Kind::Ident | Kind::AttributeStart => true,
            Kind::Punct => match t.value.as_slice() {
                b"::" | b"->" | b"?->" => true,
                // a function returning by reference
                b"&" => s.is_keyword(s.prev_meaningful(p), b"function"),
                _ => false,
            },
            Kind::Keyword => {
                s.is_keyword(prev, b"function")
                    || s.is_keyword(prev, b"new")
                    || (is_qualified && s.is_keyword(prev, b"namespace"))
            }
            _ => false,
        };
        if is_other {
            return false;
        }
    }
    // "strlen(...)" is a first-class callable
    let dots = s
        .next_meaningful(open)
        .filter(|&n| s.is_punct(Some(n), b"..."));
    if s.is_punct(dots.and_then(|dots| s.next_meaningful(dots)), b")") {
        return false;
    }
    is_qualified || !names_attribute(s, i)
}

/// The name at i comes after a comma of "#[A, B]".
pub(super) fn names_attribute(s: &Stream, i: usize) -> bool {
    let Some(comma) = s
        .prev_non_whitespace(i)
        .filter(|&p| s.is_punct(Some(p), b","))
    else {
        return false;
    };
    let mut depth = 0;
    for j in (0..comma).rev() {
        let t = s.at(j);
        match t.kind {
            Kind::AttributeStart if depth == 0 => return true,
            Kind::AttributeEnd => return false,
            Kind::Punct => match t.value.as_slice() {
                b")" | b"]" | b"}" => depth += 1,
                b"(" | b"[" | b"{" if depth == 0 => return false,
                b"(" | b"[" | b"{" => depth -= 1,
                _ => {}
            },
            _ => {}
        }
    }
    false
}

/// A subset: any other name is left alone.
#[rustfmt::skip]
const FUNCTIONS: &[&str] = &[
    "strlen", "count", "sizeof", "is_array", "is_string", "is_int",
    "is_integer", "is_bool", "is_null", "is_object", "is_callable", "is_numeric",
    "is_float", "is_a", "is_iterable", "array_map", "array_filter", "array_merge",
    "array_keys", "array_values", "array_key_exists", "in_array", "implode", "explode",
    "str_replace", "str_repeat", "substr", "strpos", "stripos", "strrpos",
    "strtolower", "strtoupper", "ucfirst", "lcfirst", "ucwords", "trim",
    "ltrim", "rtrim", "sprintf", "printf", "vsprintf", "number_format",
    "json_encode", "json_decode", "preg_match", "preg_replace", "preg_split", "preg_match_all",
    "preg_quote", "sort", "rsort", "usort", "uasort", "uksort",
    "ksort", "krsort", "asort", "arsort", "array_push", "array_pop",
    "array_shift", "array_unshift", "array_slice", "array_splice", "array_reverse", "array_unique",
    "array_flip", "array_combine", "array_column", "array_sum", "array_product", "array_reduce",
    "array_search", "array_fill", "array_diff", "array_intersect", "array_pad", "array_chunk",
    "array_key_first", "array_key_last", "max", "min", "abs", "ceil",
    "floor", "round", "intval", "floatval", "strval", "boolval",
    "gettype", "settype", "function_exists", "method_exists", "class_exists", "interface_exists",
    "property_exists", "defined", "define", "constant", "call_user_func", "call_user_func_array",
    "func_get_args", "func_num_args", "compact", "extract", "print_r", "var_dump",
    "var_export", "serialize", "unserialize", "base64_encode", "base64_decode", "md5",
    "sha1", "hash", "dechex", "hexdec", "date", "time",
    "mktime", "strtotime", "microtime", "str_pad", "str_split", "str_contains",
    "str_starts_with", "str_ends_with", "wordwrap", "nl2br", "htmlspecialchars", "htmlentities",
    "strip_tags", "addslashes", "stripslashes", "ord", "chr", "intdiv",
    "fmod", "pow", "sqrt", "rand", "mt_rand", "random_int",
    "array_is_list",
];
