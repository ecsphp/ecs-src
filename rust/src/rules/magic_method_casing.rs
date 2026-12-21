use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

const MAGIC_METHODS: &[&[u8]] = &[
    b"__construct",
    b"__destruct",
    b"__call",
    b"__callStatic",
    b"__get",
    b"__set",
    b"__isset",
    b"__unset",
    b"__sleep",
    b"__wakeup",
    b"__serialize",
    b"__unserialize",
    b"__toString",
    b"__invoke",
    b"__set_state",
    b"__clone",
    b"__debugInfo",
];

/// Fixes the casing of magic methods (__CONSTRUCT -> __construct).
pub struct MagicMethodCasing;

impl Fixer for MagicMethodCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\MagicMethodCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/MagicMethodCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        MAGIC_METHODS.iter().any(|name| x.has_word(name))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Ident {
                continue;
            }
            let Some(canonical) = MAGIC_METHODS
                .iter()
                .find(|m| t.value.eq_ignore_ascii_case(m))
            else {
                continue;
            };
            // a declaration or a call; a constant named "__SET" stays
            if t.value == *canonical
                || !s
                    .next_non_whitespace(i)
                    .is_some_and(|n| s.at(n).value == b"(")
            {
                continue;
            }
            s.set_value(i, *canonical);
            changed = true;
        }
        changed
    }
}
