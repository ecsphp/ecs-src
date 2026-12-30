use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes a bare "return;" at the end of a function, method or closure body.
pub struct NoUselessReturn;

impl Fixer for NoUselessReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ReturnNotation\NoUselessReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ReturnNotation/NoUselessReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        -18
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_keyword(Some(i), b"function") || s.is_member_name(i) {
                continue;
            }
            let body = s
                .next_punct(i, &[b";", b"{"])
                .filter(|&open| s.is_punct(Some(open), b"{"))
                .and_then(|open| s.match_forward(open));
            let Some(close) = body else {
                continue;
            };
            while let Some((keyword, semicolon)) = last_return(s, close) {
                s.clear_and_merge_space(keyword);
                s.clear_and_merge_space(semicolon);
                changed = true;
            }
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

/// The "return" and ";" right before the "}" at close, unless the return is the
/// body of a control structure without braces.
fn last_return(s: &Stream, close: usize) -> Option<(usize, usize)> {
    let semicolon = s
        .prev_meaningful(close)
        .filter(|&i| s.is_punct(Some(i), b";"))?;
    let keyword = s
        .prev_meaningful(semicolon)
        .filter(|&i| s.is_keyword(Some(i), b"return"))?;
    let before = s.prev_meaningful(keyword);
    (!s.is_keyword(before, b"else") && !s.is_punct(before, b")")).then_some((keyword, semicolon))
}
