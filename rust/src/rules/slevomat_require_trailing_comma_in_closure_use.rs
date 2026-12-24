use super::slevomat_require_trailing_comma_in_call::spans_lines;
use super::slevomat_require_trailing_comma_in_declaration::parameter_list;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comma after the last variable of a multi-line closure "use".
#[derive(Clone, Copy, Default)]
pub struct RequireTrailingCommaInClosureUse {
    pub disabled: bool,
}

impl Fixer for RequireTrailingCommaInClosureUse {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInClosureUseSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireTrailingCommaInClosureUseSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("enable").and_then(Value::as_bool) {
            rule.disabled = !v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.disabled {
            return false;
        }
        let mut lists = Vec::new();
        for i in code_tokens(s) {
            if let Some((_, close)) = parameter_list(s, i)
                && let Some(word) = s.next_meaningful(close)
                && s.is_keyword(Some(word), b"use")
                && let Some(open) = s.next_meaningful(word)
                && s.is_punct(Some(open), b"(")
                && let Some(close) = s.match_forward(open)
                && let Some(last) = s.prev_meaningful(close).filter(|&last| last > open)
                && !s.is_punct(Some(last), b",")
                && spans_lines(s, open, close)
            {
                lists.push(close);
            }
        }
        for &close in lists.iter().rev() {
            add_comma(s, close);
        }
        if !lists.is_empty() {
            relex(s);
        }
        !lists.is_empty()
    }
}

/// The comma goes after the last comment, after the line break that ends it.
fn add_comma(s: &mut Stream, close: usize) {
    let last = s.prev_non_whitespace(close).unwrap_or(close);
    let mut at = last + 1;
    if s.at(last).is_line_comment() && at < close {
        let space = s.at(at).value.to_vec();
        let len = space.iter().position(|&c| c == b'\n').map_or(0, |p| p + 1);
        let (line_break, indent) = space.split_at(len);
        s.set_value(at, line_break);
        at += 1;
        s.insert_at(at, Token::new(Kind::Whitespace, indent));
    }
    s.insert_at(at, Token::new(Kind::Punct, b","));
}
