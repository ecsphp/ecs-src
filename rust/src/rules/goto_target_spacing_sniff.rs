use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space between a label and its colon: "end :" -> "end:".
pub struct GotoTargetSpacingSniff;

impl Fixer for GotoTargetSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\GotoTargetSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/GotoTargetSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            if s.kind(i + 1) == Kind::Whitespace && s.is_punct(Some(i + 2), b":") && is_label(s, i)
            {
                s.remove_at(i + 1);
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

fn is_label(s: &Stream, i: usize) -> bool {
    if s.kind(i) != Kind::Ident || s.is_any_punct(s.prev_meaningful(i), &[b"(", b",", b"::"]) {
        return false;
    }
    for j in (0..i).rev() {
        if s.kind(j) == Kind::OpenTag && !s.at(j).value.starts_with(b"<?=")
            || s.is_any_punct(Some(j), &[b";", b"{"])
        {
            return true;
        }
        if s.is_any_punct(Some(j), &[b"::", b"?"]) || s.is_any_keyword(Some(j), &[b"case", b"enum"])
        {
            return false;
        }
    }
    false
}
