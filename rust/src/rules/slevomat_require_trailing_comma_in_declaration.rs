use super::slevomat_require_trailing_comma_in_call::{add_commas, spans_lines};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a comma after the last parameter of a multi-line declaration.
#[derive(Clone, Copy, Default)]
pub struct RequireTrailingCommaInDeclaration {
    pub disabled: bool,
}

impl Fixer for RequireTrailingCommaInDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireTrailingCommaInDeclarationSniff.php")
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
        let mut ends = Vec::new();
        for i in code_tokens(s) {
            if let Some((open, close)) = parameter_list(s, i)
                && let Some(last) = s.prev_meaningful(close).filter(|&last| last > open)
                && !s.is_punct(Some(last), b",")
                && spans_lines(s, open, close)
            {
                ends.push(last);
            }
        }
        add_commas(s, ends)
    }
}

/// The parentheses of the parameters of the "function" or "fn" at i.
pub(super) fn parameter_list(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
        return None;
    }
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    if s.is_keyword(Some(i), b"function") && matches!(s.kind(open), Kind::Ident | Kind::Keyword) {
        open = s.next_meaningful(open)?;
    }
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    Some((open, s.match_forward(open)?))
}
