use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Merges "else if" into "elseif".
pub struct Elseif;

impl Fixer for Elseif {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\ElseifFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/ElseifFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            let gap = s.at(i + 1);
            if s.is_keyword(Some(i), b"else")
                && gap.kind == Kind::Whitespace
                && !gap.has_newline()
                && s.is_keyword(Some(i + 2), b"if")
            {
                s.set_value(i, b"elseif");
                s.replace_range(i + 1, i + 2, Vec::new());
                changed = true;
            }
            i += 1;
        }
        changed
    }
}
