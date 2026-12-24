use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Moves else, catch, finally and the while of do to the line of the "}", or
/// with next_line to a line of their own.
#[derive(Clone, Copy, Default)]
pub struct ControlStructureContinuationPosition {
    pub next_line: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(position) = options.get("position").and_then(Value::as_str) {
            f.next_line = position == "next_line";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 2..s.len() {
            if s.kind(i) == Kind::Keyword
                && s.kind(i - 1) == Kind::Whitespace
                && s.at(i - 1).has_newline() != self.next_line
                && s.is_punct(Some(i - 2), b"}")
                && continues_structure(s, i)
            {
                let space = if self.next_line {
                    [b"\n", s.detect_indent(i).as_slice()].concat()
                } else {
                    b" ".to_vec()
                };
                s.set_value(i - 1, space);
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
