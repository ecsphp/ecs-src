use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the braces of a free block and of a group import of one name:
/// "use A\{B};" -> "use A\B;".
pub struct NoUnneededBraces;

impl Fixer for NoUnneededBraces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoUnneededBracesFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if s.is_punct(Some(i), b"{")
                && let Some(prev) = s.prev_meaningful(i)
                && let Some(close) = s.match_forward(i)
                && (follows_statement(s, prev)
                    || (s.is_punct(Some(prev), b"\\") && holds_one_name(s, i, close)))
            {
                s.remove_at(close);
                s.remove_at(i);
                changed = true;
            }
        }
        changed
    }
}

fn follows_statement(s: &Stream, prev: usize) -> bool {
    let t = s.at(prev);
    t.kind == Kind::OpenTag
        || (t.kind == Kind::Punct && matches!(t.value.as_slice(), b"{" | b"}" | b":" | b";"))
}

fn holds_one_name(s: &Stream, open: usize, close: usize) -> bool {
    !(open + 1..close).any(|j| {
        s.is_punct(Some(j), b",") || (s.kind(j) == Kind::Whitespace && s.at(j).has_newline())
    })
}
