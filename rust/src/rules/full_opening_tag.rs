use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Replaces the short open tag "<?" with "<?php"; "<?=" is left alone.
pub struct FullOpeningTag;

impl Fixer for FullOpeningTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\FullOpeningTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/FullOpeningTagFixer.php")
    }

    fn priority(&self) -> i32 {
        98
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            let t = s.at(i);
            let short = t.value == b"<?";
            if t.kind == Kind::OpenTag
                && (short || (t.value != b"<?php" && t.value.eq_ignore_ascii_case(b"<?php")))
            {
                s.set_value(i, b"<?php");
                // "<?$x" must not become "<?php$x"
                if short && i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace {
                    s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                }
                changed = true;
            }
            i += 1;
        }
        changed
    }
}
