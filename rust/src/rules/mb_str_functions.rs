use crate::calls::{arguments, imports, is_global_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Calls the multibyte versions of string functions.
pub struct MbStrFunctions;

impl Fixer for MbStrFunctions {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\MbStrFunctionsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/MbStrFunctionsFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::Ident {
                continue;
            }
            let name = &s.at(i).value;
            let function = FUNCTIONS
                .iter()
                .find(|(function, _)| name.eq_ignore_ascii_case(function));
            let Some((name, counts)) = function else {
                continue;
            };
            let is_replaced = if is_global_call(s, i) {
                let open = s.next_meaningful(i);
                open.and_then(|open| Some(arguments(s, open, s.match_forward(open)?).len()))
                    .is_some_and(|count| counts.contains(&count))
            } else {
                !s.is_punct(s.next_meaningful(i), b"(") && is_function_import(s, i)
            };
            if is_replaced {
                s.set_value(i, [b"mb_", *name].concat());
                changed = true;
            }
        }
        changed
    }
}

/// Functions with the argument counts that the multibyte version takes too.
const FUNCTIONS: &[(&[u8], &[usize])] = &[
    (b"str_split", &[1, 2, 3]),
    (b"stripos", &[2, 3]),
    (b"stristr", &[2, 3]),
    (b"strlen", &[1]),
    (b"strpos", &[2, 3]),
    (b"strrchr", &[2]),
    (b"strripos", &[2, 3]),
    (b"strrpos", &[2, 3]),
    (b"strstr", &[2, 3]),
    (b"strtolower", &[1]),
    (b"strtoupper", &[1]),
    (b"substr", &[2, 3]),
    (b"substr_count", &[2, 3, 4]),
];

/// "use function strlen;", unless the multibyte function is imported too
fn is_function_import(s: &Stream, i: usize) -> bool {
    let mut before = s.prev_meaningful(i);
    if s.is_punct(before, b"\\") {
        before = before.and_then(|slash| s.prev_meaningful(slash));
    }
    let is_import = s.is_keyword(before, b"function")
        && s.is_keyword(before.and_then(|f| s.prev_meaningful(f)), b"use");
    let multibyte = [b"mb_", s.at(i).value.as_slice()].concat();
    is_import
        && !imports(s)
            .iter()
            .any(|import| import.is_function && import.short.eq_ignore_ascii_case(&multibyte))
}
