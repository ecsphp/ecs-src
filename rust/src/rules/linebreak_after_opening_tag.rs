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
        if s.len() < 2
            || s.kind(0) != Kind::OpenTag
            || !s.at(0).value.eq_ignore_ascii_case(b"<?php")
            || s.kind(1) != Kind::Whitespace
            || s.at(1).value.starts_with(b"\n")
            || s.at(1).value.starts_with(b"\r\n")
            || !s.is_monolithic_php()
        {
            return false;
        }
        // one-line files stay
        if !s
            .tokens()
            .iter()
            .any(|t| t.kind == Kind::Whitespace && t.value.contains(&b'\n'))
        {
            return false;
        }
        let rest = s.space_after_tag(1).to_vec();
        s.set_value(1, [b"\n".as_slice(), &rest].concat());
        true
    }
}
