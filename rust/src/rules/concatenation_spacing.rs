use crate::calls::{punct, relex};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space around ".": "$a . 'b'" -> "$a.'b'".
pub struct ConcatenationSpacing;

impl Fixer for ConcatenationSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Strings/ConcatenationSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // from the end, so the indexes before stay valid
        for i in (1..s.len()).rev() {
            // the last token but one is not checked
            if !s.is_punct(Some(i), b".") || i + 2 >= s.len() {
                continue;
            }
            if s.is_phpcs_space(i + 1) {
                s.remove_at(i + 1);
                wrap_number(s, i + 1);
                changed = true;
            }
            let follows_heredoc = s.prev_meaningful(i).is_some_and(|p| s.at(p).ends_heredoc());
            if !follows_heredoc && s.is_phpcs_space(i - 1) {
                if s.drop_phpcs_space(i - 1) && i > 1 {
                    wrap_number(s, i - 2);
                }
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// "1 . 2" would become the number "1.2".
fn wrap_number(s: &mut Stream, i: usize) {
    if i < s.len() && s.kind(i) == Kind::Number {
        s.insert_at(i + 1, punct(b")"));
        s.insert_at(i, punct(b"("));
    }
}
