use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Breaks the line between the end of a heredoc and "," or "]".
pub struct SpaceAfterCommaHereNowDoc;

impl Fixer for SpaceAfterCommaHereNowDoc {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\SpaceAfterCommaHereNowDocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/SpaceAfterCommaHereNowDocFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let ends: Vec<usize> = (1..s.len())
            .filter(|&i| s.is_any_punct(Some(i), &[b",", b"]"]) && s.at(i - 1).ends_heredoc())
            .collect();
        for &i in ends.iter().rev() {
            s.insert_at(i, Token::new(Kind::Whitespace, b"\n"));
        }
        !ends.is_empty()
    }
}
