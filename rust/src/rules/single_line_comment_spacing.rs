use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts a space after "//" or "#" and inside a single-line "/* ... */":
/// "//foo" -> "// foo".
pub struct SingleLineCommentSpacing;

impl Fixer for SingleLineCommentSpacing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\SingleLineCommentSpacingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/SingleLineCommentSpacingFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Comment {
                continue;
            }
            let v = t.value.as_slice();
            let fixed = if v.starts_with(b"/*") {
                if v.len() < 5 || v[2] == b'*' || v.contains(&b'\n') || !v.ends_with(b"*/") {
                    continue;
                }
                let text = v[..v.len() - 2].trim_ascii_end();
                with_leading_space(&[text, b" */"].concat(), 2)
            } else if v.starts_with(b"//") {
                if v.len() < 3 {
                    continue;
                }
                with_leading_space(v, 2)
            } else {
                if v.len() < 2 || v[1] == b'[' {
                    continue;
                }
                with_leading_space(v, 1)
            };
            if fixed != v {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        changed
    }
}

/// Adds a space after the "//", "/*" or "#", which is as long as marker.
fn with_leading_space(comment: &[u8], marker: usize) -> Vec<u8> {
    let (marker, text) = comment.split_at(marker);
    let has_space = matches!(text.first(), Some(b' ' | b'\t'));
    let space: &[u8] = if has_space { b"" } else { b" " };
    [marker, space, text].concat()
}
