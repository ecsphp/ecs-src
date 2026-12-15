use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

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
            let t = s.at(i);
            if !t.is_trivia() || !t.value.windows(2).any(|w| w == b"\r\n") {
                continue;
            }
            let mut v = Vec::with_capacity(t.value.len());
            for (k, &c) in t.value.iter().enumerate() {
                if c != b'\r' || t.value.get(k + 1) != Some(&b'\n') {
                    v.push(c);
                }
            }
            s.set_value(i, v);
            changed = true;
        }
        changed
    }
}
