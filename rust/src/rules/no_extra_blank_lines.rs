use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Keeps at most one blank line in a row.
pub struct NoExtraBlankLines;

impl Fixer for NoExtraBlankLines {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoExtraBlankLinesFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::Whitespace {
                continue;
            }
            // the removal of an import can leave two in a row
            if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
                let merged = [s.at(i).value.as_slice(), &s.at(i + 1).value].concat();
                s.set_value(i, merged);
                s.remove_at(i + 1);
            }
            let mut line_breaks = 0;
            let mut v = s.at(i).value.clone();
            v.retain(|&c| {
                line_breaks = if c == b'\n' { line_breaks + 1 } else { 0 };
                line_breaks < 3
            });
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}
