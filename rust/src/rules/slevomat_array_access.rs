use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space before an offset: "$a [0] [1]" -> "$a[0][1]".
pub struct ArrayAccess;

impl Fixer for ArrayAccess {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Arrays\ArrayAccessSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Arrays/ArrayAccessSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_punct(Some(i), b"[") && reads_offset(s, i) && s.kind(i - 1) == Kind::Whitespace
            {
                let mut start = i - 1;
                while s.kind(start - 1) == Kind::Whitespace {
                    start -= 1;
                }
                s.replace_range(start, i - 1, Vec::new());
                changed = true;
            }
        }
        changed
    }
}

/// Whether a variable or another offset stands before the "[" at i.
fn reads_offset(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_non_whitespace(i) else {
        return false;
    };
    s.kind(prev) == Kind::Variable
        || s.is_punct(Some(prev), b"]")
            && s.match_backward(prev)
                .is_some_and(|open| s.is_offset_open(open))
}
