use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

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
        let mut i = 0;
        while i < s.len() {
            i += 1;
            let t = s.at(i - 1);
            if !t.is_comment() {
                continue;
            }
            if t.is_line_comment() {
                // the space before a "?>" that ends the comment
                if i < s.len() && s.kind(i) == Kind::Whitespace {
                    let v = &s.at(i).value;
                    let start = v.iter().take_while(|&&c| matches!(c, b' ' | b'\t')).count();
                    if start == v.len() {
                        s.remove_at(i);
                        changed = true;
                    } else if start > 0 {
                        s.set_value(i, v[start..].to_vec());
                        changed = true;
                    }
                }
            }
            let t = s.at(i - 1);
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
                s.set_value(i - 1, v);
                changed = true;
            }
        }
        changed
    }
}
