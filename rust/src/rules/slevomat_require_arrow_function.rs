use crate::calls::{relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::signatures::{is_closure, parentheses};
use crate::statements::semicolon;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns closures that only return a value into arrow functions, with
/// disallow_nested none that holds a closure or an arrow function.
#[derive(Clone, Copy, Default)]
pub struct RequireArrowFunction {
    pub disallow_nested: bool,
    pub disabled: bool,
}

impl Fixer for RequireArrowFunction {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireArrowFunctionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("allowNested").and_then(Value::as_bool) {
            rule.disallow_nested = !v;
        }
        if let Some(v) = options.get("enable").and_then(Value::as_bool) {
            rule.disabled = !v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.disabled {
            return false;
        }
        let mut changed = false;
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            // constant expressions allow closures, but no arrow functions
            if let Some(start) = s.attribute_start_of(i) {
                i = start;
            } else if s.is_keyword(Some(i), b"function")
                && is_closure(s, i)
                && let Some((end, tokens)) = arrow_function(s, i, self.disallow_nested)
            {
                s.replace_range(i, end, tokens);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The last token of the closure and the tokens of the arrow function for it.
fn arrow_function(s: &Stream, i: usize, disallow_nested: bool) -> Option<(usize, Vec<Token>)> {
    const INCLUDES: &[&[u8]] = &[b"include", b"include_once", b"require", b"require_once"];
    let (_, parameters_end) = parentheses(s, i)?;
    let mut import = None;
    let mut next = s.next_meaningful(parameters_end)?;
    if s.is_keyword(Some(next), b"use") {
        let end = s.match_forward(s.next_meaningful(next)?)?;
        if (next..end).any(|j| s.is_punct(Some(j), b"&")) {
            return None;
        }
        next = s.next_meaningful(end)?;
        import = Some(next);
    }
    let open = match s.is_punct(Some(next), b"{") {
        true => next,
        false => s.next_punct(next, &[b"{"])?,
    };
    let close = s.match_forward(open)?;
    let is_nested = |j: usize| {
        s.is_keyword(Some(j), b"fn") || (s.is_keyword(Some(j), b"function") && is_closure(s, j))
    };
    if disallow_nested && (open + 1..close).any(is_nested) {
        return None;
    }
    let keyword = s
        .next_meaningful(open)
        .filter(|&n| s.is_keyword(Some(n), b"return"))?;
    let end = semicolon(s, keyword)?;
    let value = s.next_non_whitespace(keyword)?;
    let is_only_statement = (end..close).all(|j| s.at(j).is_trivia() || s.is_punct(Some(j), b";"));
    // the included file sees all variables around the arrow function
    let includes = import.is_some() && (keyword..end).any(|j| s.is_any_keyword(Some(j), INCLUDES));
    if !is_only_statement
        || includes
        || s.next_meaningful(keyword) == Some(end)
        || s.has_comment(open, keyword)
        || s.has_comment(end, close)
    {
        return None;
    }
    let mut out = vec![Token::new(Kind::Keyword, b"fn")];
    out.extend_from_slice(&s.tokens()[i + 1..=parameters_end]);
    let head = import.unwrap_or(parameters_end + 1);
    let head_end = s.prev_non_whitespace(open)? + 1;
    if head < head_end {
        out.extend_from_slice(&s.tokens()[head..head_end]);
    }
    out.extend([space(), Token::new(Kind::Punct, b"=>"), space()]);
    out.extend_from_slice(&s.tokens()[value..end]);
    Some((close, out))
}
