use super::no_whitespace_before_comma_in_array::opens_instantiation;
use crate::calls::block_end;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::words::clear_parenthesis;

/// Drops the parentheses that PHP 8.4 does not need around "new":
/// "(new Foo())->bar()" -> "new Foo()->bar()". With use_parentheses it adds them.
#[derive(Clone, Copy, Default)]
pub struct NewExpressionParentheses {
    pub use_parentheses: bool,
}

impl Fixer for NewExpressionParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NewExpressionParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NewExpressionParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        29
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("use_parentheses").and_then(Value::as_bool) {
            f.use_parentheses = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len().saturating_sub(2)).rev() {
            if s.is_keyword(Some(i), b"new")
                && let Some(end) = expression_end(s, i)
            {
                changed |= if self.use_parentheses {
                    wrap(s, i, end)
                } else {
                    unwrap(s, i, end)
                };
            }
        }
        changed
    }
}

/// Last token of the "new" expression at i, which has arguments or a body.
fn expression_end(s: &Stream, i: usize) -> Option<usize> {
    let class = s.next_meaningful(i)?;
    if s.is_keyword(Some(class), b"class") {
        let arguments = s
            .next_meaningful(class)
            .filter(|&open| s.is_punct(Some(open), b"("))
            .and_then(|open| s.match_forward(open));
        let body = s.next_punct(arguments.unwrap_or(class), &[b"{"])?;
        return s.match_forward(body);
    }
    let open = if s.is_punct(Some(class), b"(") {
        s.next_meaningful(s.match_forward(class)?)?
    } else {
        after_class_name(s, class)?
    };
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    s.match_forward(open)
}

fn after_class_name(s: &Stream, start: usize) -> Option<usize> {
    let mut i = start;
    while is_class_name_part(s, i) {
        i = s.next_meaningful(block_end(s, i).unwrap_or(i))?;
    }
    (i != start).then_some(i)
}

fn is_class_name_part(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Ident | Kind::Variable)
        || s.is_any_punct(Some(i), &[b"\\", b"[", b"->", b"?->", b"::"])
        || (s.is_punct(Some(i), b"{")
            && s.prev_meaningful(i)
                .is_some_and(|p| s.at(p).is(Kind::Variable, b"$")))
}

/// The parentheses around start..=end, when they only wrap the instantiation.
fn wrapping(s: &Stream, start: usize, end: usize) -> Option<(usize, usize)> {
    let (open, close) = (s.prev_meaningful(start)?, s.next_meaningful(end)?);
    let wraps = s.is_punct(Some(open), b"(")
        && s.match_forward(open) == Some(close)
        && (opens_instantiation(s, open) || follows_cast(s, open));
    wraps.then_some((open, close))
}

/// Puts start..=end in parentheses when a member follows it.
fn wrap(s: &mut Stream, start: usize, end: usize) -> bool {
    if wrapping(s, start, end).is_some()
        || !s.is_any_punct(s.next_meaningful(end), &[b"->", b"?->", b"::"])
    {
        return false;
    }
    s.insert_at(end + 1, Token::new(Kind::Punct, b")"));
    s.insert_at(start, Token::new(Kind::Punct, b"("));
    true
}

/// Drops the parentheses around start..=end when a member follows them.
fn unwrap(s: &mut Stream, start: usize, end: usize) -> bool {
    let Some((open, close)) = wrapping(s, start, end) else {
        return false;
    };
    if !s.is_any_punct(s.next_meaningful(close), &[b"->", b"?->", b"::"]) {
        return false;
    }
    clear_parenthesis(s, open);
    clear_parenthesis(s, close);
    true
}

fn follows_cast(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i)
        .and_then(|p| s.match_backward(p))
        .is_some_and(|open| s.is_cast_paren(open))
}
