use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Writes an endless loop as "while (true)" instead of "for (;;)" or "do {} while (true);".
pub struct EmptyLoopCondition;

impl Fixer for EmptyLoopCondition {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\EmptyLoopConditionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/EmptyLoopConditionFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !(0..s.len()).any(|i| endless_loop(s, i).is_some()) {
            return false;
        }
        s.fold_tag_space();
        for i in (1..s.len()).rev() {
            let Some((end, do_keyword)) = endless_loop(s, i) else {
                continue;
            };
            for j in i..=end {
                if !s.at(j).is_comment() {
                    s.clear_and_merge_space(j);
                }
            }
            if let Some(keyword) = do_keyword {
                s.clear(keyword);
            }
            let header = vec![
                Token::new(Kind::Keyword, b"while"),
                Token::new(Kind::Whitespace, b" "),
                Token::new(Kind::Punct, b"("),
                Token::new(Kind::Ident, b"true"),
                Token::new(Kind::Punct, b")"),
            ];
            s.insert_slice_at(do_keyword.unwrap_or(i), header);
        }
        s.clear_empty_tokens();
        s.unfold_tag_space();
        true
    }
}

/// The last token of the loop header at i, and the "do" when it ends a do-while.
fn endless_loop(s: &Stream, i: usize) -> Option<(usize, Option<usize>)> {
    let is_for = s.is_keyword(Some(i), b"for");
    if !is_for && !s.is_keyword(Some(i), b"while")
        || s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"])
    {
        return None;
    }
    let open = (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"("))?;
    let close = s.match_forward(open)?;
    let header: Vec<&Token> = s.tokens()[open + 1..close]
        .iter()
        .filter(|t| !t.is_trivia())
        .collect();
    match header[..] {
        [a, b] if is_for && a.is(Kind::Punct, b";") && b.is(Kind::Punct, b";") => {
            Some((close, None))
        }
        [a] if !is_for && a.is(Kind::Ident, b"true") => {
            let do_keyword = s.do_of_while(i)?;
            let end = s
                .next_meaningful(close)
                .filter(|&n| s.is_punct(Some(n), b";"))?;
            Some((end, Some(do_keyword)))
        }
        _ => None,
    }
}
