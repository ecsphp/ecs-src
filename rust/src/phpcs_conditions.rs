//! Negates conditions like Slevomat does, port of blink's `slevomat_condition.go`.

use std::ops::RangeInclusive;

use crate::phpcs_file::PhpcsFile;
use crate::token::Kind;

fn boolean_operator(f: &PhpcsFile, i: usize) -> Option<&'static [u8]> {
    const WORDS: &[&[u8]] = &[b"and", b"or", b"xor"];
    if f.is(i, b"&&") {
        Some(b"&&")
    } else if f.is(i, b"||") {
        Some(b"||")
    } else {
        WORDS.iter().find(|word| f.is_keyword(i, word)).copied()
    }
}

fn find_in(
    f: &PhpcsFile,
    range: &RangeInclusive<usize>,
    accepts: impl Fn(usize) -> bool,
) -> Option<usize> {
    f.find(*range.start()..range.end() + 1, accepts)
}

/// The negated code of the tokens. is_nested tells a part of a longer condition.
/// None where Slevomat runs into broken code.
pub fn negate(f: &PhpcsFile, range: RangeInclusive<usize>, is_nested: bool) -> Option<Vec<u8>> {
    let (start, end) = range.into_inner();
    let mut first = f.find(start..f.len(), |i| !f.is_trivia(i))?;
    let mut last = f.prev_code(end + 1)?;
    if f.is(first, b"(") && f.partner(first) == Some(last) {
        first = f.next_code(first)?;
        last = f.prev_code(last)?;
    }
    if first > last {
        return None;
    }
    let mut out = f.content_of(start..first);
    out.extend(negate_part(f, first..=last, is_nested)?);
    out.extend(f.content_of(last + 1..end + 1));
    Some(out)
}

fn without_not(condition: &[u8]) -> Vec<u8> {
    let rest = condition.strip_prefix(b"!").unwrap_or(condition);
    rest.trim_ascii_start().to_vec()
}

fn negate_part(f: &PhpcsFile, range: RangeInclusive<usize>, is_nested: bool) -> Option<Vec<u8>> {
    let (start, end) = (*range.start(), *range.end());
    let condition = f.content_of(start..end + 1);
    match condition.to_ascii_lowercase().as_slice() {
        b"true" => return Some(b"false".to_vec()),
        b"false" => return Some(b"true".to_vec()),
        _ => {}
    }
    let is_joined = find_in(f, &range, |i| boolean_operator(f, i).is_some()).is_some();
    let is_negated = f.is(start, b"!");
    if is_negated && let Some(open) = f.next_code(start).filter(|&open| f.is(open, b"(")) {
        if is_nested && is_joined {
            return Some(without_not(&condition));
        }
        let closer = f.partner(open)?;
        let after = f.next_code(closer).filter(|&after| after <= end);
        if after.is_none_or(|after| after == end) {
            return Some(f.content_of(open + 1..closer));
        }
    }
    if is_joined {
        return negate_joined(f, range);
    }
    if is_negated {
        return Some(without_not(&condition));
    }
    let binds_weaker = |i: usize| {
        f.is_keyword(i, b"instanceof") || f.is(i, b"&") || f.is(i, b"??") || f.is(i, b"?")
    };
    if find_in(f, &range, binds_weaker).is_some() {
        return Some([b"!(", condition.as_slice(), b")"].concat());
    }
    let is_not_call = [b"!", condition.as_slice()].concat();
    let is_call = |open: Option<usize>| {
        open.is_some_and(|open| f.is(open, b"(") && f.partner(open) == Some(end))
    };
    let mut at = Some(start);
    if f.is_plain_name(start) {
        at = f.next_code(start);
        if is_call(at) {
            return Some(is_not_call);
        }
    }
    if let Some(at) = at.filter(|&at| f.is_variable(at) || f.is_class_keyword(at)) {
        // Slevomat goes on from the start of the file when it finds no end
        let after = f.next_code(identifier_end(f, at).unwrap_or(0));
        if is_call(after) {
            return Some(is_not_call);
        }
    }
    if find_in(f, &range, |i| negated_comparison(f, i).is_some()).is_none() {
        return Some(is_not_call);
    }
    let mut out = Vec::new();
    let mut i = start;
    while i <= end {
        if f.is(i, b"(") {
            let closer = f.partner(i)?;
            out.extend(f.content_of(i..closer + 1));
            i = closer;
        } else {
            out.extend_from_slice(negated_comparison(f, i).unwrap_or_else(|| f.content(i)));
        }
        i += 1;
    }
    Some(out)
}

fn negated_comparison(f: &PhpcsFile, i: usize) -> Option<&'static [u8]> {
    if f.kind(i) != Kind::Punct {
        return None;
    }
    let negated: &[u8] = match f.orig(i) {
        b"==" => b"!=",
        b"!=" | b"<>" => b"==",
        b"===" => b"!==",
        b"!==" => b"===",
        b">=" => b"<",
        b"<=" => b">",
        b">" => b"<=",
        b"<" => b">=",
        _ => return None,
    };
    Some(negated)
}

/// "$a && $b" -> "!$a || !$b"
fn negate_joined(f: &PhpcsFile, range: RangeInclusive<usize>) -> Option<Vec<u8>> {
    let (start, end) = (*range.start(), *range.end());
    let as_a_whole = || Some([b"!(", f.content_of(start..end + 1).as_slice(), b")"].concat());
    if find_in(f, &range, |i| boolean_operator(f, i) == Some(b"xor")).is_some() {
        return as_a_whole();
    }
    let mut out = Vec::new();
    let mut part_start = start;
    let mut operator = None;
    let mut i = start;
    while i <= end {
        if f.is(i, b"(") {
            i = f.partner(i)?;
        } else if let Some(found) = boolean_operator(f, i) {
            if operator.is_some_and(|operator| operator != found) {
                return as_a_whole();
            }
            operator = Some(found);
            out.extend(negate(f, part_start..=i.checked_sub(1)?, true)?);
            let negated: &[u8] = match found {
                b"&&" => b"||",
                b"||" => b"&&",
                b"and" => b"or",
                _ => b"and",
            };
            out.extend_from_slice(negated);
            part_start = i + 1;
        }
        i += 1;
    }
    // all operators are deeper, as in "a($b && $c)": Slevomat calls itself with the
    // same code until PHP crashes
    let is_wrapped = f.is(start, b"(") && f.partner(start) == Some(end);
    if operator.is_none() && !is_wrapped {
        return None;
    }
    out.extend(negate(f, part_start..=end, true)?);
    Some(out)
}

/// The end of "$a->b['c']" or "A::b" that starts at i.
fn identifier_end(f: &PhpcsFile, start: usize) -> Option<usize> {
    let next = f.next_code(start);
    if (f.is_class_keyword(start) || f.is_name(start)) && f.is(next, b"::") {
        return end_after_operator(f, next?);
    }
    if !f.is_variable(start) {
        return None;
    }
    end_after_part(f, start)
}

fn end_after_operator(f: &PhpcsFile, operator: usize) -> Option<usize> {
    let mut next = f.next_code(operator)?;
    if f.kind(next) == Kind::Variable && f.orig(next) == b"$" {
        next = f.next_code(next)?;
    }
    if f.is(next, b"{") {
        next = f.partner(next).unwrap_or(next);
    }
    end_after_part(f, next)
}

fn end_after_part(f: &PhpcsFile, part: usize) -> Option<usize> {
    let Some(next) = f.next_code(part) else {
        return Some(part);
    };
    if f.is_member_operator(next) {
        return end_after_operator(f, next);
    }
    if f.is(next, b"[")
        && !f.opens_short_array(next)
        && let Some(closer) = f.partner(next)
    {
        return end_after_part(f, closer);
    }
    Some(part)
}
