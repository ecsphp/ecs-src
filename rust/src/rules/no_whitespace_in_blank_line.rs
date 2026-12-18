use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes spaces and tabs from otherwise-empty lines. Only interior lines of
/// a whitespace run are cleared; its first and last segments belong to other
/// fixers.
pub struct NoWhitespaceInBlankLine;

impl Fixer for NoWhitespaceInBlankLine {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoWhitespaceInBlankLineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoWhitespaceInBlankLineFixer.php")
    }

    fn priority(&self) -> i32 {
        -99
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Whitespace {
                continue;
            }
            let mut segments: Vec<&[u8]> = t.value.split(|&c| c == b'\n').collect();
            let n = segments.len();
            if n <= 2 || segments[1..n - 1].iter().all(|seg| seg.is_empty()) {
                continue;
            }
            for seg in &mut segments[1..n - 1] {
                *seg = b"";
            }
            let v = segments.join(&b'\n');
            s.set_value(i, v);
            changed = true;
        }
        changed
    }
}
