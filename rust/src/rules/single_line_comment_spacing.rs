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
                if v.starts_with(b"/**") || v.len() < 4 || !v.ends_with(b"*/") || t.has_newline() {
                    continue;
                }
                let inner = &v[2..v.len() - 2];
                let left: &[u8] = if inner.first().is_some_and(|&c| !is_blank(c)) {
                    b" "
                } else {
                    b""
                };
                let right: &[u8] = if inner.last().is_some_and(|&c| !is_blank(c)) {
                    b" "
                } else {
                    b""
                };
                [b"/*", left, inner, right, b"*/"].concat()
            } else {
                let (marker, rest) = v.split_at(if v.starts_with(b"//") { 2 } else { 1 });
                if rest.first().is_none_or(|&c| is_blank(c)) {
                    continue;
                }
                [marker, b" ", rest].concat()
            };
            if fixed != v {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        changed
    }
}

fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t')
}
