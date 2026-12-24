use super::require_null_coalesce_operator::{chain_start, end_of, significant};
use crate::calls::{block_end, punct, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::ScopeMap;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let enabled = sniff_properties::bool(options, "enable", true);
        let check_if_conditions = sniff_properties::bool(options, "checkIfConditions", false);
        with_options(
            RequireNullCoalesceEqualOperator,
            (enabled, check_if_conditions),
            |&(enabled, check_if_conditions), s| {
                if !enabled {
                    return false;
                }
                let mut changed = false;
                // an assignment in a shortened if can be shortened in turn
                while fix_assignments(s) | (check_if_conditions && fix_ifs(s)) {
                    changed = true;
                }
                changed
            },
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_assignments(s)
    }
}

fn fix_assignments(s: &mut Stream) -> bool {
    let mut changed = false;
    while code_tokens(s).into_iter().any(|i| shorten(s, i)) {
        relex(s);
        changed = true;
    }
    changed
}

/// "if ($a === null) { $a = $b; }" -> "$a ??= $b;"
fn fix_ifs(s: &mut Stream) -> bool {
    fix_file(s, |f| {
        let map = ScopeMap::new(f);
        for i in 0..f.len() {
            if f.is(i, b"=") {
                shorten_if(f, &map, i);
            }
        }
    })
}

fn shorten_if(f: &PhpcsFixer, map: &ScopeMap, equal: usize) -> Option<()> {
    let keyword = *f.scopes().conditions(equal).last()?;
    if map.code[keyword] != "if" {
        return None;
    }
    let (opener, closer) = (map.opener[keyword]?, map.closer[keyword]?);
    if let Some(next) = f.next_code(closer)
        && matches!(map.code[next], "elseif" | "else")
    {
        return None;
    }
    let open = f.next_code(keyword).filter(|&open| f.is(open, b"("))?;
    let close = f.partner(open)?;
    let tested_start = f.next_code(open)?;
    let tested_end = identifier_end(f, tested_start)?;
    let identical = f.next_code(tested_end).filter(|&i| f.is(i, b"==="))?;
    let null = f.next_code(identical).filter(|&i| is_null(f, i))?;
    if f.next_code(null) != Some(close) {
        return None;
    }
    let assigned_start = f.next_code(opener)?;
    let assigned_end = identifier_end(f, assigned_start)?;
    if f.next_code(assigned_end) != Some(equal) {
        return None;
    }
    let variable = identifier(f, tested_start, tested_end);
    if variable != identifier(f, assigned_start, assigned_end) {
        return None;
    }
    let semicolon = f.find(equal + 1..f.len(), |i| f.is(i, b";"))?;
    if f.next_code(semicolon) != Some(closer) {
        return None;
    }
    let value_start = f.next_code(equal)?;
    let value = map.without_indent(f, value_start..semicolon + 1, &f.indentation(keyword));
    let code = [variable.as_slice(), b" ??= ", trim(&value)].concat();
    f.changeset(|| f.change_range(keyword..closer + 1, &code));
    Some(())
}

fn is_null(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Ident && f.orig(i).eq_ignore_ascii_case(b"null") && !f.is_name(i)
}

/// IdentificatorHelper::getContent
fn identifier(f: &PhpcsFile, start: usize, end: usize) -> Vec<u8> {
    let code = (start..=end).filter(|&i| !f.is_empty(i));
    code.flat_map(|i| f.content(i).iter().copied()).collect()
}

fn is_dollar(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Variable && f.orig(i) == b"$"
}

fn opens_offset(f: &PhpcsFile, i: Option<usize>) -> bool {
    i.is_some_and(|i| f.is(i, b"[") && !f.opens_short_array(i))
}

/// IdentificatorHelper::findEndPointer
fn identifier_end(f: &PhpcsFile, mut start: usize) -> Option<usize> {
    if f.is_name(start) {
        while f.is_name(start + 1) {
            start += 1;
        }
    } else if is_dollar(f, start) {
        start = f.next_code(start)?;
    }
    let next = f.next_code(start);
    if (f.is_class_keyword(start) || f.is_name(start)) && f.is(next, b"::") {
        return end_after_operator(f, next?);
    }
    if !f.is_variable(start) {
        return None;
    }
    if f.is_member_operator(next) {
        return end_after_operator(f, next?);
    }
    if opens_offset(f, next) {
        return end_after_part(f, start);
    }
    Some(start)
}

fn end_after_operator(f: &PhpcsFile, operator: usize) -> Option<usize> {
    let mut next = f.next_code(operator)?;
    if is_dollar(f, next) {
        next = f.next_code(next)?;
    }
    if f.is(next, b"{")
        && let Some(closer) = f.partner(next)
    {
        return end_after_part(f, closer);
    }
    end_after_part(f, next)
}

fn end_after_part(f: &PhpcsFile, part: usize) -> Option<usize> {
    let next = f.next_code(part);
    if f.is_member_operator(next) {
        return end_after_operator(f, next?);
    }
    if opens_offset(f, next)
        && let Some(closer) = next.and_then(|next| f.partner(next))
    {
        return end_after_part(f, closer);
    }
    Some(part)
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
