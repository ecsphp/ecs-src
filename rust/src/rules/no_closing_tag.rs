use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the closing "?>" of a file that is only PHP.
pub struct NoClosingTag;

impl Fixer for NoClosingTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\NoClosingTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/NoClosingTagFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let Some(tag) = (0..s.len()).find(|&i| s.kind(i) == Kind::CloseTag) else {
            return false;
        };
        if !s.is_monolithic_php() {
            return false;
        }
        let last = s.prev_meaningful(tag);
        let from = tag - usize::from(tag > 0 && s.kind(tag - 1) == Kind::Whitespace);
        // PHP lexes one blank as part of "<?php"
        let after_tag = from > 0 && from < tag && s.kind(from - 1) == Kind::OpenTag;
        s.replace_range(from, s.len() - 1, Vec::new());
        if from > 0 && s.at(from - 1).is_line_comment() {
            let comment = s.at(from - 1).value.trim_ascii_end().to_vec();
            s.set_value(from - 1, comment);
        }
        if let Some(last) = last.filter(|&last| {
            let ends_group_import = s
                .match_backward(last)
                .is_some_and(|open| s.is_punct(s.prev_meaningful(open), b"\\"));
            s.kind(last) != Kind::OpenTag
                && (ends_group_import || !s.is_any_punct(Some(last), &[b";", b"}"]))
        }) {
            s.insert_at(last + 1, Token::new(Kind::Punct, b";"));
        } else if after_tag {
            s.insert_at(from, Token::new(Kind::Whitespace, b"\n"));
        }
        true
    }
}
