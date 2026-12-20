use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;
use std::collections::HashSet;
use std::sync::LazyLock;

/// Lowercases calls and imports of PHP's functions: "StrLen($a)" -> "strlen($a)".
pub struct LowercasePhpFunctionsSniff;

/// Copied from blink, whose bin/php-builtin-functions.sh generates it.
static FUNCTIONS: LazyLock<HashSet<&[u8]>> = LazyLock::new(|| {
    include_str!("../php_functions.txt")
        .split_whitespace()
        .map(str::as_bytes)
        .collect()
});

impl Fixer for LowercasePhpFunctionsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\LowercasePHPFunctionsSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/PHP/LowercasePHPFunctionsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut in_attribute = false;
        for i in 0..s.len() {
            match s.kind(i) {
                Kind::AttributeStart => in_attribute = true,
                Kind::AttributeEnd => in_attribute = false,
                Kind::Ident if !in_attribute => {}
                _ => continue,
            }
            if s.kind(i) != Kind::Ident || !s.at(i).value.iter().any(u8::is_ascii_uppercase) {
                continue;
            }
            let lower = s.at(i).value.to_ascii_lowercase();
            if FUNCTIONS.contains(lower.as_slice()) && names_function(s, i) {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// The name at i is called or imported as a function without a namespace.
fn names_function(s: &Stream, i: usize) -> bool {
    let mut start = i;
    if i > 0 && s.is_punct(Some(i - 1), b"\\") {
        if i > 1 && matches!(s.kind(i - 2), Kind::Ident | Kind::Keyword) {
            return false;
        }
        start = i - 1;
    }
    let next = s.next_meaningful(i);
    if next == Some(i + 1) && s.is_punct(next, b"\\") {
        return false;
    }
    let mut before = s.prev_meaningful(start);
    while s.is_punct(before, b"&") {
        before = before.and_then(|reference| s.prev_meaningful(reference));
    }
    if !s.is_punct(next, b"(") {
        let is_import = s.is_keyword(before, b"function")
            && s.is_keyword(before.and_then(|f| s.prev_meaningful(f)), b"use");
        return next.is_some() && start == i && is_import;
    }
    !s.is_any_keyword(before, &[b"function", b"new"])
        && !s.is_any_punct(before, &[b"->", b"?->", b"::"])
}
