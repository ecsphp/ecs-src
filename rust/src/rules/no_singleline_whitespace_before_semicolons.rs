use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes single-line whitespace before a semicolon: "$x = 1 ;" -> "$x = 1;".
pub struct NoSinglelineWhitespaceBeforeSemicolons;

impl Fixer for NoSinglelineWhitespaceBeforeSemicolons {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\NoSinglelineWhitespaceBeforeSemicolonsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/NoSinglelineWhitespaceBeforeSemicolonsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        s.fold_tag_space();
        for i in (1..s.len()).rev() {
            if !s.at(i).is(Kind::Punct, b";") {
                continue;
            }
            let prev = s.at(i - 1);
            if prev.kind != Kind::Whitespace || prev.value.iter().any(|&c| c == b'\n' || c == b'\r')
            {
                continue;
            }
            // keep the space in an empty for() condition: "for ($i = 0; ; ++$i)"
            if s.is_punct(s.prev_non_whitespace(i - 1), b";") {
                continue;
            }
            s.remove_at(i - 1);
            changed = true;
        }
        s.unfold_tag_space();
        changed
    }
}
