use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes spaces and tabs at the end of a line. Like PHP-CS-Fixer, a
/// whitespace token is trimmed only up to its first line break, and a
/// single-line token only when it is the file's last.
pub struct NoTrailingWhitespace;

impl Fixer for NoTrailingWhitespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoTrailingWhitespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let last = s.len().saturating_sub(1);
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Whitespace {
                continue;
            }
            let nl = t.value.iter().position(|&c| c == b'\n' || c == b'\r');
            if nl.is_none() && i != last {
                continue;
            }
            // an open tag that already ends the line leaves this token's head
            // as the next line's indentation
            if i > 0 && s.kind(i - 1) == Kind::OpenTag && s.at(i - 1).value.ends_with(b"\n") {
                continue;
            }
            let (head, rest) = t.value.split_at(nl.unwrap_or(t.value.len()));
            let keep = head
                .iter()
                .rposition(|&c| c != b' ' && c != b'\t')
                .map_or(0, |p| p + 1);
            if keep != head.len() {
                let v = [&head[..keep], rest].concat();
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}
