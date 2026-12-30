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
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"else") {
                continue;
            }
            let Some(keyword) = s
                .next_meaningful(i)
                .filter(|&n| s.is_keyword(Some(n), b"if") && !is_alternative(s, n))
            else {
                continue;
            };
            // the space after a comment and "if" goes with the "if"
            if s.at(s.prev_non_whitespace(keyword).unwrap_or(i))
                .is_comment()
                && s.kind(keyword + 1) == Kind::Whitespace
            {
                s.remove_at(keyword + 1);
            }
            s.remove_at(keyword);
            if s.kind(i + 1) == Kind::Whitespace {
                s.remove_at(i + 1);
            }
            s.set_value(i, b"elseif");
            changed = true;
        }
        changed
    }
}

/// "if (...):"
fn is_alternative(s: &Stream, keyword: usize) -> bool {
    let close = s
        .next_meaningful(keyword)
        .and_then(|open| s.match_forward(open));
    s.is_punct(close.and_then(|close| s.next_meaningful(close)), b":")
}
