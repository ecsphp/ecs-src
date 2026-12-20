use crate::calls::space;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// "enum A :string" -> "enum A: string"
pub struct BackedEnumTypeSpacing;

impl Fixer for BackedEnumTypeSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/BackedEnumTypeSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"enum") || !s.is_class_like(i) {
                continue;
            }
            let Some(colon) = s
                .next_punct(i, &[b":", b"{"])
                .filter(|&colon| s.is_punct(Some(colon), b":"))
            else {
                continue;
            };
            let is_space = |s: &Stream, i: usize| s.kind(i) == Kind::Whitespace;
            if !is_space(s, colon + 1) {
                s.insert_at(colon + 1, space());
                changed = true;
            } else if s.phpcs_width(colon + 1) != 1 || s.at(colon + 1).has_newline() {
                s.set_value(colon + 1, b" ");
                changed = true;
            }
            if is_space(s, colon - 1) && !s.at(colon - 2).is_comment() {
                s.remove_at(colon - 1);
                changed = true;
            }
        }
        changed
    }
}
