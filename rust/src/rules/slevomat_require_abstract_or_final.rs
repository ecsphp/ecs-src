use super::final_class::is_extended;
use crate::calls::{relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes classes final that are neither abstract nor final, but not those that
/// another class in the file extends.
pub struct RequireAbstractOrFinal;

impl Fixer for RequireAbstractOrFinal {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireAbstractOrFinalSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireAbstractOrFinalSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"class")
                || s.is_member_name(i)
                || s.is_anonymous_class(i)
                || s.next_meaningful(i)
                    .is_none_or(|name| s.kind(name) != Kind::Ident)
            {
                continue;
            }
            let mut before = s.prev_meaningful(i);
            if s.is_keyword(before, b"readonly") {
                before = before.and_then(|readonly| s.prev_meaningful(readonly));
            }
            if !s.is_any_keyword(before, &[b"abstract", b"final"]) && !is_extended(s, i) {
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"final"), space()]);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}
