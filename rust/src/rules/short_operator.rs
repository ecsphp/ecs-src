use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Shortens "$a = $a + 1" to "$a += 1" for the operators that is_candidate
/// takes, like AbstractShortOperatorFixer.
pub(super) fn shorten(s: &mut Stream, is_candidate: impl Fn(&Stream, usize) -> bool) -> bool {
    let mut changed = false;
    for i in (1..s.len()).rev() {
        if i < s.len() && s.kind(i) == Kind::Punct && is_candidate(s, i) {
            changed |= shorten_at(s, i).is_some();
        }
    }
    if changed {
        s.clear_empty_tokens();
    }
    changed
}

type Range = (usize, usize);

fn shorten_at(s: &mut Stream, operator: usize) -> Option<()> {
    let before = range_before(s, operator)?;
    let equals = s
        .prev_meaningful(before.0)
        .filter(|&i| s.is_punct(Some(i), b"="))?;
    let target = range_before(s, equals)?;
    let ahead = s.prev_meaningful(target.0)?;
    let is_statement = if s.is_punct(Some(ahead), b":") {
        is_label_colon(s, ahead)
    } else if s.is_punct(Some(ahead), b")") {
        s.match_backward(ahead)
            .is_none_or(|open| !s.is_cast_paren(open))
    } else {
        s.kind(ahead) == Kind::OpenTag
            || s.is_keyword(Some(ahead), b"return")
            || s.is_any_punct(Some(ahead), &[b";", b"{", b"}", b"(", b","])
    };
    if !is_statement {
        return None;
    }
    let repeated = if is_same(s, target, before) {
        before
    } else {
        let is_commutative = s.is_any_punct(Some(operator), &[b"*", b"|", b"&", b"^"]);
        Some(range_after(s, operator)?)
            .filter(|&after| is_commutative && is_same(s, target, after))?
    };
    let assignment = [s.at(operator).value.as_slice(), b"="].concat();
    s.set_value(equals, assignment);
    s.clear_and_merge_space(operator);
    for i in (repeated.0..=repeated.1).rev() {
        if !s.at(i).is_trivia() {
            s.clear_and_merge_space(i);
        }
    }
    for i in [equals, target.1] {
        let Some(next) = (i + 1..s.len()).find(|&j| !s.at(j).value.is_empty()) else {
            continue;
        };
        if s.is_inline_space(next) || s.kind(next) != Kind::Whitespace {
            s.ensure_blank_at(next);
        }
    }
    Some(())
}

/// The ":" at i ends "default", "case 1" or the head of a control structure.
fn is_label_colon(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_meaningful(i) else {
        return false;
    };
    s.is_any_keyword(Some(prev), &[b"default", b"else"])
        || s.is_keyword(s.prev_meaningful(prev), b"case")
        || is_control_head(s, prev)
}

/// The ")" at i closes the condition of a control structure.
fn is_control_head(s: &Stream, i: usize) -> bool {
    let controls: [&[u8]; 5] = [b"if", b"elseif", b"for", b"foreach", b"while"];
    s.is_punct(Some(i), b")")
        && s.match_backward(i)
            .is_some_and(|open| s.is_any_keyword(s.prev_meaningful(open), &controls))
}

fn range_before(s: &Stream, i: usize) -> Option<Range> {
    let end = s.prev_meaningful(i)?;
    if s.is_any_punct(Some(end), &[b",", b"(", b"[", b"{"]) || s.kind(end) == Kind::AttributeStart {
        return Some((i, i));
    }
    let mut start = end;
    let mut prev = end;
    while is_operand_part(s, prev) && !is_control_head(s, prev) {
        if s.is_any_punct(Some(prev), &[b"]", b")", b"}"]) {
            prev = s.match_backward(prev)?;
        }
        start = prev;
        prev = s.prev_meaningful(prev)?;
    }
    if s.is_punct(Some(prev), b"->") {
        start = range_before(s, prev)?.0;
    } else if s.is_punct(Some(prev), b"::") {
        start = range_before(s, s.prev_meaningful(prev)?)?.0;
    }
    Some((start, end))
}

fn is_operand_part(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Variable | Kind::Ident)
        || s.is_any_punct(Some(i), &[b"]", b")", b"\\"])
        || (s.is_punct(Some(i), b"}")
            && s.match_backward(i)
                .is_some_and(|open| !s.is_block_open(open)))
}

fn range_after(s: &Stream, i: usize) -> Option<Range> {
    let start = s.next_meaningful(i)?;
    let mut end = start;
    while let Some(next) = s.next_meaningful(end) {
        if s.kind(next) == Kind::CloseTag
            || s.is_any_punct(Some(next), &[b";", b",", b")", b"]", b"}"])
        {
            break;
        }
        end = if s.is_any_punct(Some(next), &[b"(", b"[", b"{"]) {
            s.match_forward(next)?
        } else {
            next
        };
    }
    Some((start, end))
}

/// The same code but for whitespace, comments and parentheses around it.
fn is_same(s: &Stream, a: Range, b: Range) -> bool {
    let meaningful = |(mut start, mut end): Range| {
        while start < end && s.is_punct(Some(start), b"(") && s.is_punct(Some(end), b")") {
            start = s.next_meaningful(start).unwrap_or(end);
            end = s.prev_meaningful(end).unwrap_or(start);
        }
        s.tokens()[start..=end.max(start)]
            .iter()
            .filter(|t| !t.is_trivia())
            .map(|t: &Token| (t.kind, &t.value))
    };
    meaningful(a).eq(meaningful(b))
}

/// The operator at i is in the value of an assignment to a variable, "$a = ...",
/// not to a property or an offset.
pub(super) fn has_plain_target(s: &Stream, operator: usize) -> bool {
    range_before(s, operator)
        .and_then(|before| s.prev_meaningful(before.0))
        .filter(|&equals| s.is_punct(Some(equals), b"="))
        .and_then(|equals| range_before(s, equals))
        .is_some_and(|(start, end)| start == end && s.kind(start) == Kind::Variable)
}
