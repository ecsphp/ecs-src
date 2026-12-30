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
        let mut class_end = 0;
        for i in 1..s.len() {
            if i >= class_end && s.is_class_like(i) && !s.is_member_name(i) {
                class_end = s
                    .next_punct(i, &[b"{"])
                    .and_then(|open| s.match_forward(open))
                    .unwrap_or(i);
            }
            let t = s.at(i);
            if t.kind != Kind::Ident || !t.value.starts_with(b"__") {
                continue;
            }
            let canonical = MAGIC_METHODS
                .iter()
                .find(|name| t.value.eq_ignore_ascii_case(name));
            let Some(canonical) = canonical.filter(|name| t.value != **name) else {
                continue;
            };
            let prev = s.prev_meaningful(i);
            let is_method = (s.is_keyword(prev, b"function") && i < class_end)
                || s.is_any_punct(prev, &[b"->", b"?->"])
                || (s.is_punct(prev, b"::")
                    && (*canonical == b"__callStatic" || *canonical == b"__set_state"));
            if is_method && s.is_punct(s.next_meaningful(i), b"(") {
                s.set_value(i, *canonical);
                changed = true;
            }
        }
        changed
    }
}
