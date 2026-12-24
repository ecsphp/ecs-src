use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Writes an endless loop as "while (true)" instead of "for (;;)" or "do {} while (true);",
/// or with the style "for" as "for(;;)".
#[derive(Clone, Copy, Default)]
pub struct EmptyLoopCondition {
    pub for_style: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(style) = options.get("style").and_then(Value::as_str) {
            f.for_style = style == "for";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !(1..s.len()).any(|i| self.endless_loop(s, i).is_some()) {
            return false;
        }
        s.fold_tag_space();
        for i in (1..s.len()).rev() {
            let Some((end, do_keyword)) = self.endless_loop(s, i) else {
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
            let header = if self.for_style {
                vec![
                    Token::new(Kind::Keyword, b"for"),
                    Token::new(Kind::Punct, b"("),
                    Token::new(Kind::Punct, b";"),
                    Token::new(Kind::Punct, b";"),
                    Token::new(Kind::Punct, b")"),
                ]
            } else {
                vec![
                    Token::new(Kind::Keyword, b"while"),
                    Token::new(Kind::Whitespace, b" "),
                    Token::new(Kind::Punct, b"("),
                    Token::new(Kind::Ident, b"true"),
                    Token::new(Kind::Punct, b")"),
                ]
            };
            s.insert_slice_at(do_keyword.unwrap_or(i), header);
        }
        s.clear_empty_tokens();
        s.unfold_tag_space();
        true
    }
}

/// The last token of the loop header at i, and the "do" when it ends a do-while.
impl EmptyLoopCondition {
    fn endless_loop(&self, s: &Stream, i: usize) -> Option<(usize, Option<usize>)> {
        let is_for = s.is_keyword(Some(i), b"for") && !self.for_style;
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
                let Some(do_keyword) = s.do_of_while(i) else {
                    return self.for_style.then_some((close, None));
                };
                let end = s
                    .next_meaningful(close)
                    .filter(|&n| s.is_punct(Some(n), b";"))?;
                Some((end, Some(do_keyword)))
            }
            _ => None,
        }
    }
}
