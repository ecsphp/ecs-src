use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Replaces an empty loop body with a semicolon: "while (next()) {}" -> "while (next());".
pub struct EmptyLoopBody;

impl Fixer for EmptyLoopBody {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\EmptyLoopBodyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/EmptyLoopBodyFixer.php")
    }

    fn priority(&self) -> i32 {
        39
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if let Some((open, close)) = empty_body(s, i) {
                s.set_value(open, b";");
                s.remove_and_merge_space(close);
                changed = true;
            }
        }
        changed
    }
}

/// The braces of the body, when the keyword at i starts a loop that does nothing.
fn empty_body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let is_loop = s.is_any_keyword(Some(i), &[b"for", b"foreach", b"while"]);
    if !is_loop || s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"]) {
        return None;
    }
    let header = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let open = s
        .next_meaningful(s.match_forward(header)?)
        .filter(|&n| s.is_punct(Some(n), b"{"))?;
    // a comment in the body stays
    let close = s
        .next_non_whitespace(open)
        .filter(|&n| s.is_punct(Some(n), b"}"))?;
    Some((open, close))
}
