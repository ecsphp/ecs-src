use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Normalizes CRLF to LF in whitespace and comments; strings keep theirs.
pub struct LineEnding;

impl Fixer for LineEnding {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\LineEndingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/LineEndingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            // PHP lexes the line break after "?>" as part of it
            let is_after_close_tag =
                s.kind(i) == Kind::InlineHtml && i > 0 && s.kind(i - 1) == Kind::CloseTag;
            let t = s.at(i);
            let end = match t.kind {
                _ if t.is_trivia() || t.kind == Kind::OpenTag => t.value.len(),
                _ if is_after_close_tag && t.value.starts_with(b"\r\n") => 2,
                _ => continue,
            };
            if !t.value[..end].contains(&b'\r') {
                continue;
            }
            let mut v = Vec::with_capacity(t.value.len());
            for (k, &c) in t.value[..end].iter().enumerate() {
                if c != b'\r' {
                    v.push(c);
                } else if t.value.get(k + 1) != Some(&b'\n') {
                    v.push(b'\n');
                }
            }
            v.extend_from_slice(&t.value[end..]);
            s.set_value(i, v);
            changed = true;
        }
        changed
    }
}
