use super::require_null_coalesce_operator::{chain_start, end_of, significant};
use crate::calls::{block_end, punct, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Shortens "$a = $a ?? $b" to "$a ??= $b".
pub struct RequireNullCoalesceEqualOperator;

impl Fixer for RequireNullCoalesceEqualOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireNullCoalesceEqualOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while code_tokens(s).into_iter().any(|i| shorten(s, i)) {
            relex(s);
            changed = true;
        }
        changed
    }
}

const OPERATORS: &[&[u8]] = &[
    b"+", b"-", b"*", b"/", b"%", b"**", b"<=>", b"??", b"&", b"|", b"^", b"<<", b">>",
];

fn shorten(s: &mut Stream, i: usize) -> bool {
    let coalesce = s
        .is_punct(Some(i), b"=")
        .then(|| repeated_coalesce(s, i))
        .flatten();
    if let Some(coalesce) = coalesce {
        s.replace_range(i, coalesce, vec![punct(b"??=")]);
    }
    coalesce.is_some()
}

/// The "??" when the "=" at i starts "= $a ?? $b;" after the same "$a".
fn repeated_coalesce(s: &Stream, i: usize) -> Option<usize> {
    let end = s.prev_meaningful(i)?;
    let start = chain_start(s, end)?;
    // Slevomat takes a block of no control structure before it for a part of the name
    let follows_free_block = s.prev_meaningful(start).is_some_and(|p| {
        s.is_punct(Some(p), b"}")
            && s.match_backward(p)
                .is_some_and(|open| s.brace_owner(open).is_none())
    });
    let variable = significant(s, start, end + 1);
    // a constant has no "$", and "static $a ??= 1" is no PHP
    if !variable.iter().any(|t| t.kind == Kind::Variable)
        || follows_free_block
        || s.is_keyword(s.prev_meaningful(start), b"static")
        || variable
            .iter()
            .any(|t| t.is(Kind::Punct, b"++") || t.is(Kind::Punct, b"--"))
    {
        return None;
    }
    let last = end_of(s, i, &variable)?;
    let coalesce = s
        .next_meaningful(last)
        .filter(|&n| s.is_punct(Some(n), b"??"))?;
    let has_operator = (coalesce + 1..s.len())
        .take_while(|&j| !s.is_punct(Some(j), b";"))
        .any(|j| s.is_any_punct(Some(j), OPERATORS));
    (!has_operator && !is_in_condition(s, coalesce)).then_some(coalesce)
}

/// "$a ?? $b ? $c : $d" reads the "??" as a condition.
fn is_in_condition(s: &Stream, coalesce: usize) -> bool {
    let mut i = coalesce + 1;
    while i < s.len() && !s.is_any_punct(Some(i), &[b";", b",", b")", b"]", b"}"]) {
        if s.is_punct(Some(i), b"?") {
            return true;
        }
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    false
}
