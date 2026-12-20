use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Trims spaces and tabs at the end of each line of a comment.
pub struct NoTrailingWhitespaceInComment;

impl Fixer for NoTrailingWhitespaceInComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\NoTrailingWhitespaceInCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/NoTrailingWhitespaceInCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.is_comment() {
                continue;
            }
            let lines: Vec<&[u8]> = t
                .value
                .split(|&c| c == b'\n')
                .map(|line| {
                    let end = line
                        .iter()
                        .rposition(|c| !matches!(c, b' ' | b'\t'))
                        .map_or(0, |p| p + 1);
                    &line[..end]
                })
                .collect();
            let v = lines.join(&b'\n');
            if v != t.value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}
