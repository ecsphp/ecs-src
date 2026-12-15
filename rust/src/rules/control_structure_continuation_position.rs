use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Moves else, catch, finally and the while of do to the line of the "}".
pub struct ControlStructureContinuationPosition;

impl Fixer for ControlStructureContinuationPosition {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\ControlStructureContinuationPositionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/ControlStructureContinuationPositionFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 2..s.len() {
            if s.kind(i) == Kind::Keyword
                && s.kind(i - 1) == Kind::Whitespace
                && s.at(i - 1).has_newline()
                && s.is_punct(Some(i - 2), b"}")
                && continues_structure(s, i)
            {
                s.set_value(i - 1, b" ");
                changed = true;
            }
        }
        changed
    }
}

fn continues_structure(s: &Stream, i: usize) -> bool {
    match s.at(i).value.to_ascii_lowercase().as_slice() {
        b"else" | b"elseif" | b"catch" | b"finally" => true,
        b"while" => {
            let owner = s.match_backward(i - 2).and_then(|open| s.brace_owner(open));
            s.is_keyword(owner, b"do")
        }
        _ => false,
    }
}
