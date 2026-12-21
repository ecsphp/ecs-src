use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ensures one blank line after the opening "<?php" tag. Like PHP-CS-Fixer, it
/// only runs on files that are only PHP and hold a newline.
pub struct BlankLineAfterOpeningTag;

impl Fixer for BlankLineAfterOpeningTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\BlankLineAfterOpeningTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/BlankLineAfterOpeningTagFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s.is_monolithic_php()
            || s.tokens()
                .iter()
                .any(|t| t.kind == Kind::OpenTag && t.value == b"<?=")
            || !s
                .tokens()
                .iter()
                .any(|t| t.kind == Kind::Whitespace && t.value.contains(&b'\n'))
        {
            return false;
        }
        let open = usize::from(s.kind(0) == Kind::InlineHtml);
        if open >= s.len()
            || s.kind(open) != Kind::OpenTag
            || !s.at(open).value.eq_ignore_ascii_case(b"<?php")
        {
            return false;
        }
        let has_ws = open + 1 < s.len() && s.kind(open + 1) == Kind::Whitespace;
        let ws = if has_ws {
            s.at(open + 1).value.to_vec()
        } else {
            Vec::new()
        };
        // T_OPEN_TAG takes one space, tab or newline; without a newline in it,
        // the fixer rewrites the tag to "<?php\n"
        let (tag_tail, rest) = ws.split_at(if ws.starts_with(b"\r\n") {
            2
        } else {
            ws.len().min(1)
        });
        let mut want = if tag_tail.contains(&b'\n') {
            tag_tail.to_vec()
        } else {
            b"\n".to_vec()
        };
        // the token after the tag, if any, must hold a newline too
        let next = open + 1 + usize::from(has_ws);
        if !rest.contains(&b'\n') && (!rest.is_empty() || next < s.len()) {
            want.push(b'\n');
        }
        want.extend_from_slice(rest);
        if want == ws {
            return false;
        }
        if has_ws {
            s.set_value(open + 1, want);
        } else {
            s.insert_at(open + 1, Token::new(Kind::Whitespace, want));
        }
        true
    }
}
