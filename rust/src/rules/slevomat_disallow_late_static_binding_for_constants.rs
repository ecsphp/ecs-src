use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Reads constants from self: "static::A" -> "self::A".
pub struct DisallowLateStaticBindingForConstants;

impl Fixer for DisallowLateStaticBindingForConstants {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\DisallowLateStaticBindingForConstantsSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/DisallowLateStaticBindingForConstantsSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"static") && reads_constant(s, i) {
                s.set(i, Token::new(Kind::Ident, b"self"));
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn reads_constant(s: &Stream, i: usize) -> bool {
    let name = s
        .next_meaningful(i)
        .filter(|&colons| s.is_punct(Some(colons), b"::"))
        .and_then(|colons| s.next_meaningful(colons));
    name.is_some_and(|name| {
        matches!(s.kind(name), Kind::Ident | Kind::Keyword)
            && !s.at(name).value.eq_ignore_ascii_case(b"class")
            && !s.is_punct(s.next_meaningful(name), b"(")
    })
}
