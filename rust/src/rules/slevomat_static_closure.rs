use super::static_lambda::{is_bound, lambda_body};
use crate::calls::{relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token, split_binary_prefix};

/// Makes closures and arrow functions static that use neither $this nor parent.
pub struct StaticClosure;

impl Fixer for StaticClosure {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\StaticClosureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/StaticClosureSniff.php")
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
                || is_passed_to_bind(s, i)
            {
                continue;
            }
            let Some((start, end)) = lambda_body(s, i) else {
                continue;
            };
            if !(start..=end).any(|j| may_use_this(s, j)) && !is_bound(s, i, end) {
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"static"), space()]);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// "Closure::bind(function () {}, $a)"
fn is_passed_to_bind(s: &Stream, i: usize) -> bool {
    let open = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"("));
    let name = open.and_then(|open| s.prev_meaningful(open));
    name.is_some_and(|name| s.kind(name) == Kind::Ident && s.at(name).value == b"bind")
}

fn may_use_this(s: &Stream, i: usize) -> bool {
    const INCLUDES: &[&[u8]] = &[b"include", b"include_once", b"require", b"require_once"];
    let t = s.at(i);
    match t.kind {
        // "$$name" can be $this
        Kind::Variable if t.value == b"$" => {
            let next = s.next_meaningful(i);
            next.is_some_and(|n| s.kind(n) == Kind::Variable || s.is_punct(Some(n), b"{"))
        }
        Kind::Variable => t.value.eq_ignore_ascii_case(b"$this"),
        Kind::String => mentions_this(&t.value),
        Kind::Keyword => s.is_any_keyword(Some(i), INCLUDES),
        Kind::Ident => {
            let is_name =
                t.value.eq_ignore_ascii_case(b"parent") || t.value.eq_ignore_ascii_case(b"eval");
            is_name && !s.is_member_name(i)
        }
        _ => false,
    }
}

/// Like in Slevomat, an escaped "\$this" counts.
fn mentions_this(v: &[u8]) -> bool {
    let (_, v) = split_binary_prefix(v);
    let is_nowdoc = v
        .strip_prefix(b"<<<")
        .is_some_and(|label| label.trim_ascii_start().starts_with(b"'"));
    !v.starts_with(b"'")
        && !is_nowdoc
        && v.windows(5).enumerate().any(|(at, name)| {
            let next = v.get(at + 5);
            name == b"$this" && !next.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
        })
}
