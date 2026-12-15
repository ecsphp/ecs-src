use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;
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
        let mut last = None;
        let mut open_tags = 0;
        for (i, t) in s.tokens().iter().enumerate() {
            match t.kind {
                Kind::InlineHtml if !trim_space(&t.value).is_empty() => return false,
                Kind::OpenTag => open_tags += 1,
                Kind::CloseTag => last = Some(i),
                _ => {}
            }
        }
        // several blocks ("?> <?php") are a template
        let Some(last) = last.filter(|_| open_tags <= 1) else {
            return false;
        };
        if s.tokens()[last + 1..]
            .iter()
            .any(|t| !matches!(t.kind, Kind::Whitespace | Kind::InlineHtml))
        {
            return false;
        }
        s.replace_range(last, s.len() - 1, Vec::new());
        match s.len().checked_sub(1) {
            Some(end) if s.kind(end) == Kind::Whitespace => s.set_value(end, b"\n"),
            Some(end) => s.insert_at(end + 1, Token::new(Kind::Whitespace, b"\n")),
            None => {}
        }
        true
    }
}
