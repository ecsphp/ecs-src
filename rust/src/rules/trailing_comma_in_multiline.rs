use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comma after the last element of a multi-line array.
pub struct TrailingCommaInMultiline;

impl Fixer for TrailingCommaInMultiline {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/TrailingCommaInMultilineFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for close in (0..s.len()).rev() {
            if !s.is_punct(Some(close), b"]") {
                continue;
            }
            let Some(open) = s.match_backward(close) else {
                continue;
            };
            let Some(last) = s.prev_meaningful(close).filter(|&last| last > open) else {
                continue;
            };
            let is_multi_line =
                (last + 1..close).any(|k| s.kind(k) == Kind::Whitespace && s.at(k).has_newline());
            // PHP before 7.3 needs the line break after a heredoc
            if is_multi_line
                && !s.is_any_punct(Some(last), &[b",", b"..."])
                && !s.at(last).ends_heredoc()
                && !s.is_offset_open(open)
                && !is_destructuring(s, open, close)
            {
                s.insert_at(last + 1, Token::new(Kind::Punct, b","));
                changed = true;
            }
        }
        changed
    }
}

/// "[...] =", "as [...]" and "as $key => [...]"
fn is_destructuring(s: &Stream, open: usize, close: usize) -> bool {
    let mut prev = s.prev_meaningful(open);
    if let Some(arrow) = prev.filter(|_| s.is_punct(prev, b"=>")) {
        prev = s
            .prev_meaningful(arrow)
            .filter(|&key| s.kind(key) == Kind::Variable)
            .and_then(|key| s.prev_meaningful(key));
        return s.is_keyword(prev, b"as");
    }
    s.is_keyword(prev, b"as") || s.is_punct(s.next_meaningful(close), b"=")
}
