use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Moves code off the opening tag line in a file that is only PHP.
pub struct LinebreakAfterOpeningTag;

impl Fixer for LinebreakAfterOpeningTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\LinebreakAfterOpeningTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/LinebreakAfterOpeningTagFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if s.len() < 3
            || s.kind(0) != Kind::OpenTag
            || !s.at(0).value.eq_ignore_ascii_case(b"<?php")
        {
            return false;
        }
        let next = s.at(1);
        if next.kind != Kind::Whitespace
            || next.value.contains(&b'\n')
            || s.kind(2) == Kind::CloseTag
            || !s.is_monolithic_php()
        {
            return false;
        }
        s.set_value(1, b"\n");
        true
    }
}
