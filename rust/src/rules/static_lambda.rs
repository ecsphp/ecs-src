use crate::calls::{block_end, is_name, space};
use crate::class_like::body_open;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token, split_binary_prefix};

/// Makes closures and arrow functions static when they do not use $this.
pub struct StaticLambda;

impl Fixer for StaticLambda {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\StaticLambdaFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/StaticLambdaFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if !s.is_any_keyword(Some(i), &[b"function", b"fn"])
                || s.is_keyword(s.prev_meaningful(i), b"static")
            {
                continue;
            }
            let Some((start, end)) = lambda_body(s, i) else {
                continue;
            };
            if !can_use_this(s, start, end) && !is_bound(s, i, end) {
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"static"), space()]);
                changed = true;
            }
        }
        changed
    }
}

/// First and last token of the body, if an anonymous function starts at i.
pub(super) fn lambda_body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    let parameters_end = s.match_forward(open)?;
    if s.is_keyword(Some(i), b"function") {
        let start = s.next_punct(parameters_end, &[b"{"])?;
        return Some((start, s.match_forward(start)?));
    }
    let start = s.next_punct(parameters_end, &[b"=>"])?;
    let mut end = start;
    while let Some(next) = s.next_meaningful(end) {
        if matches!(s.kind(next), Kind::CloseTag | Kind::AttributeEnd)
            || s.is_any_punct(Some(next), &[b")", b"]", b"}", b",", b";"])
        {
            break;
        }
        end = block_end(s, next).unwrap_or(next);
    }
    Some((start, end))
}

fn can_use_this(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start;
    while i <= end {
        let t = s.at(i);
        let uses_this = match t.kind {
            Kind::Variable if t.value == b"$" => {
                let next = s.next_meaningful(i);
                next.is_some_and(|n| s.kind(n) == Kind::Variable || s.is_punct(Some(n), b"{"))
            }
            Kind::Variable => t.value.eq_ignore_ascii_case(b"$this"),
            Kind::String => interpolates_this(&t.value),
            Kind::Keyword => s.is_any_keyword(
                Some(i),
                &[b"include", b"include_once", b"require", b"require_once"],
            ),
            Kind::Ident => {
                t.value.eq_ignore_ascii_case(b"parent")
                    || (t.value.eq_ignore_ascii_case(b"eval") && !s.is_member_name(i))
            }
            _ => false,
        };
        if uses_this {
            return true;
        }
        if s.is_class_like(i) {
            // $this is another object in there
            let Some(open) = body_open(s, i) else {
                return false;
            };
            if can_use_this(s, i + 1, open) {
                return true;
            }
            let Some(close) = s.match_forward(open) else {
                return false;
            };
            i = close;
        }
        i += 1;
    }
    false
}

/// "$this" in a string that has variables
fn interpolates_this(v: &[u8]) -> bool {
    let (_, v) = split_binary_prefix(v);
    let is_nowdoc = v
        .strip_prefix(b"<<<")
        .is_some_and(|label| label.trim_ascii_start().starts_with(b"'"));
    if v.starts_with(b"'") || is_nowdoc {
        return false;
    }
    let mut i = 0;
    while i < v.len() {
        if v[i] == b'\\' {
            i += 1;
        } else if v[i..].len() >= 5 && v[i..i + 5].eq_ignore_ascii_case(b"$this") {
            let next = v.get(i + 5);
            if !next.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | 0x80..)) {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// "(function () {})->bindTo($a)" fails for static functions.
pub(super) fn is_bound(s: &Stream, i: usize, end: usize) -> bool {
    let Some(close) = s
        .next_meaningful(end)
        .filter(|&n| s.is_punct(Some(n), b")"))
    else {
        return false;
    };
    let Some(open) = s.match_backward(close) else {
        return false;
    };
    if s.next_meaningful(open) != Some(i) {
        return false;
    }
    let is_argument = s.prev_meaningful(open).is_some_and(|p| {
        is_name(s, p)
            || (s.kind(p) == Kind::Variable && s.at(p).value != b"$")
            || s.is_any_punct(Some(p), &[b")", b"]"])
    });
    let operator = s.next_meaningful(close);
    let method = operator.and_then(|operator| s.next_meaningful(operator));
    !is_argument
        && s.is_any_punct(operator, &[b"->", b"?->"])
        && method.is_some_and(|method| {
            let name = &s.at(method).value;
            name.eq_ignore_ascii_case(b"bindTo") || name.eq_ignore_ascii_case(b"call")
        })
}
