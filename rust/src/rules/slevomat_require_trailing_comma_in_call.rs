use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comma after the last argument of a call whose ")" has its own line.
#[derive(Clone, Copy, Default)]
pub struct RequireTrailingCommaInCall {
    pub disabled: bool,
}

impl Fixer for RequireTrailingCommaInCall {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInCallSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireTrailingCommaInCallSniff.php")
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
        let mut opens = Vec::new();
        for close in code_tokens(s) {
            if s.is_punct(Some(close), b"(") {
                opens.push(close);
            }
            if !s.is_punct(Some(close), b")") {
                continue;
            }
            let Some(open) = opens.pop().filter(|&open| opens_call(s, open)) else {
                continue;
            };
            let Some(last) = s.prev_meaningful(close).filter(|&last| last > open) else {
                continue;
            };
            let is_first_class_callable =
                s.is_punct(Some(last), b"...") && s.prev_meaningful(last) == Some(open);
            if !s.is_punct(Some(last), b",")
                && !is_first_class_callable
                && spans_lines(s, last + 1, close)
            {
                ends.push(last);
            }
        }
        add_commas(s, ends)
    }
}

pub(super) fn spans_lines(s: &Stream, from: usize, to: usize) -> bool {
    s.tokens()[from..to]
        .iter()
        .any(|t| t.value.contains(&b'\n'))
}

/// Puts a comma after each of the tokens.
pub(super) fn add_commas(s: &mut Stream, mut after: Vec<usize>) -> bool {
    after.sort_unstable();
    for &i in after.iter().rev() {
        s.insert_at(i + 1, Token::new(Kind::Punct, b","));
    }
    if !after.is_empty() {
        relex(s);
    }
    !after.is_empty()
}

pub(super) fn opens_call(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return false;
    };
    let t = s.at(p);
    let is_callee = match t.kind {
        // the language constructs of these names take no comma
        Kind::Ident => {
            let is_construct = [&b"eval"[..], b"__halt_compiler"]
                .iter()
                .any(|name| t.value.eq_ignore_ascii_case(name));
            !is_construct || s.is_any_punct(s.prev_meaningful(p), &[b"->", b"?->", b"::", b"\\"])
        }
        Kind::Variable => true,
        Kind::Punct => t.value == b")" && ends_expression(s, p),
        _ => s.is_any_keyword(Some(p), &[b"isset", b"unset", b"static"]),
    };
    is_callee && !s.is_any_keyword(s.prev_meaningful(p), &[b"function", b"fn"])
}

/// The ")" at i closes no cast and no head of a control structure.
fn ends_expression(s: &Stream, i: usize) -> bool {
    s.match_backward(i).is_some_and(|open| {
        !s.is_cast_paren(open)
            && !s.is_any_keyword(
                s.prev_meaningful(open),
                &[b"if", b"elseif", b"while", b"for", b"foreach", b"declare"],
            )
    })
}
