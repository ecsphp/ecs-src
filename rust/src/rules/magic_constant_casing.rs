use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

const MAGIC_CONSTANTS: &[&[u8]] = &[
    b"__LINE__",
    b"__FILE__",
    b"__DIR__",
    b"__FUNCTION__",
    b"__CLASS__",
    b"__TRAIT__",
    b"__METHOD__",
    b"__NAMESPACE__",
    b"__PROPERTY__",
];

/// Uppercases magic constants (__line__ -> __LINE__) and lowercases "::class".
pub struct MagicConstantCasing;

impl Fixer for MagicConstantCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\MagicConstantCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/MagicConstantCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        x.has_word(b"class") || MAGIC_CONSTANTS.iter().any(|name| x.has_word(name))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Ident {
                continue;
            }
            if t.value != b"class" && t.value.eq_ignore_ascii_case(b"class") {
                if s.is_punct(s.prev_meaningful(i), b"::") {
                    s.set_value(i, b"class".to_vec());
                    changed = true;
                }
                continue;
            }
            let Some(canonical) = MAGIC_CONSTANTS
                .iter()
                .find(|c| t.value.eq_ignore_ascii_case(c))
            else {
                continue;
            };
            if t.value != *canonical && !in_name_position(s, i) {
                s.set_value(i, canonical.to_vec());
                changed = true;
            }
        }
        changed
    }
}

/// The positions where PHP's TOKEN_PARSE tokenizer turns a reserved word into
/// a T_STRING: after "->", "?->", "::", "function" or "const", next to "\",
/// or as a constant, enum case or named-argument name.
fn in_name_position(s: &Stream, i: usize) -> bool {
    if s.is_punct(Some(i + 1).filter(|&n| n < s.len()), b"\\") {
        return true;
    }
    let Some(p) = s.prev_meaningful(i) else {
        return false;
    };
    let n = s.next_meaningful(i);
    if s.is_punct(n, b"=") {
        return true;
    }
    let t = s.at(p);
    if t.kind == Kind::Punct {
        if (t.value == b"(" || t.value == b",") && s.is_punct(n, b":") {
            return true;
        }
        return matches!(t.value.as_slice(), b"->" | b"?->" | b"::" | b"\\");
    }
    if s.is_keyword(Some(p), b"case") && s.is_punct(n, b";") {
        return true;
    }
    s.is_keyword(Some(p), b"function") || s.is_keyword(Some(p), b"const")
}
