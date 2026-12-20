use crate::calls::{called, is_namespace_operator, punct, refers_to_function, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Adds a leading "\" to calls of global functions in a namespace.
pub struct FullyQualifiedGlobalFunctions;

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
        for &i in calls.iter().rev() {
            s.insert_at(i, punct(b"\\"));
        }
        if !calls.is_empty() {
            relex(s);
        }
        !calls.is_empty()
    }
}
