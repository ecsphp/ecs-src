//! Parser for phpdoc types, a port of the patterns in PHP-CS-Fixer's
//! TypeExpression.

use std::cmp::Ordering;

use crate::text::{char_at, is_hspace, is_pcre_space, skip_chars};

type Span = (usize, usize);

/// Types joined with "|" or "&".
pub struct Types {
    pub end: usize,
    members: Vec<Span>,
    glues: Vec<u8>,
}

impl Types {
    /// End of the first type.
    pub fn first_end(&self) -> usize {
        self.members[0].1
    }

    /// The spans split at the outermost glue: "|" when both are in use.
    fn composite(&self) -> Option<(Vec<Span>, u8)> {
        let first = *self.glues.first()?;
        let glue = if self.glues.iter().all(|&g| g == first) {
            first
        } else {
            b'|'
        };
        let mut out = vec![self.members[0]];
        for (&g, &member) in self.glues.iter().zip(&self.members[1..]) {
            if g == glue {
                out.push(member);
            } else if let Some(last) = out.last_mut() {
                last.1 = member.1;
            }
        }
        Some((out, glue))
    }
}

/// One type, with what TypeExpression registers as its inner types.
#[derive(Default)]
struct Type {
    end: usize,
    prefix_len: usize,
    nullable_len: usize,
    array_start: usize,
    inners: Vec<Span>,
}

impl Type {
    /// The spans to sort before this type; None when PHP fails to parse them.
    fn inner_spans(self) -> Option<Vec<Span>> {
        if self.nullable_len > 0 {
            return (self.prefix_len == 0).then(|| vec![(self.nullable_len, self.end)]);
        }
        if self.array_start < self.end {
            return Some(vec![(0, self.array_start)]);
        }
        // PHP registers inner types only when they start the value
        Some(if self.prefix_len > 0 {
            Vec::new()
        } else {
            self.inners
        })
    }
}

pub fn skip_hspace(v: &[u8], i: usize) -> usize {
    skip_chars(v, i, is_hspace)
}

/// A type in brackets may go on in the next line of the docblock.
fn skip_space_and_stars(v: &[u8], i: usize) -> usize {
    skip_chars(v, i, |c| c == '*' || is_pcre_space(c))
}

fn after_word(v: &[u8], i: usize, word: &[u8]) -> Option<usize> {
    let found = v.get(i..i + word.len())?;
    found.eq_ignore_ascii_case(word).then_some(i + word.len())
}

/// The span of the types after the space at i.
fn types_after_space(v: &[u8], i: usize) -> Option<Span> {
    let start = skip_hspace(v, i);
    parse_types(v, start).map(|types| (start, types.end))
}

/// Like types_after_space, but the space is required.
fn types_after_some_space(v: &[u8], i: usize) -> Option<Span> {
    types_after_space(v, i).filter(|&(start, _)| start > i)
}

pub fn parse_types(v: &[u8], i: usize) -> Option<Types> {
    let mut end = parse_type(v, i)?.end;
    let mut members = vec![(i, end)];
    let mut glues = Vec::new();
    loop {
        let at = skip_hspace(v, end);
        let Some(&glue) = v.get(at).filter(|c| matches!(c, b'|' | b'&')) else {
            break;
        };
        let start = skip_hspace(v, at + 1);
        let Some(next) = parse_type(v, start) else {
            break;
        };
        end = next.end;
        members.push((start, end));
        glues.push(glue);
    }
    Some(Types {
        end,
        members,
        glues,
    })
}

/// Types that span all of v.
fn parse_all(v: &[u8]) -> Option<Types> {
    parse_types(v, 0).filter(|types| types.end == v.len())
}

/// The ends that the types at i can have, like PCRE tries them.
pub fn type_ends(v: &[u8], i: usize) -> Vec<usize> {
    let Some(first) = parse_type(v, i) else {
        return Vec::new();
    };
    let core = i + first.prefix_len + first.nullable_len;
    let name_end = name(v, core);
    let shorter = name_end
        .and_then(|name_end| callable_args_end(v, name_end))
        .into_iter()
        .chain(name_end);
    let mut ends = Vec::new();
    for end in array_ends(v, first.array_start)
        .into_iter()
        .chain(shorter.flat_map(|end| array_ends(v, end)))
    {
        let end = joined_types_end(v, end);
        if !ends.contains(&end) {
            ends.push(end);
        }
    }
    ends
}

/// The ends of "type[] []", the longest first.
fn array_ends(v: &[u8], mut end: usize) -> Vec<usize> {
    let mut ends = vec![end];
    while let Some(next) = empty_brackets_end(v, end) {
        end = next;
        ends.push(end);
    }
    ends.reverse();
    ends
}

fn empty_brackets_end(v: &[u8], i: usize) -> Option<usize> {
    let open = skip_hspace(v, i);
    let close = skip_hspace(v, open + 1);
    (v.get(open) == Some(&b'[') && v.get(close) == Some(&b']')).then_some(close + 1)
}

/// End of the types that "|" or "&" joins to the type that ends at end.
fn joined_types_end(v: &[u8], mut end: usize) -> usize {
    loop {
        let glue = skip_hspace(v, end);
        if !matches!(v.get(glue), Some(b'|' | b'&')) {
            return end;
        }
        match parse_type(v, skip_hspace(v, glue + 1)) {
            Some(next) => end = next.end,
            None => return end,
        }
    }
}

/// End of "name(types)", without the return type.
fn callable_args_end(v: &[u8], name_end: usize) -> Option<usize> {
    let end = callable_end(v, name_end)?;
    (name_end..end)
        .filter(|&close| v[close] == b')')
        .map(|close| close + 1)
        .find(|&close| callable_end(&v[..close], name_end) == Some(close))
}

/// TypeExpression::mapTypes: map gets each type that is no union or
/// intersection, inner ones first. None when PHP fails to parse v.
pub fn map_types(v: &[u8], map: &mut impl FnMut(&[u8]) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let (spans, is_single) = match parse_all(v)?.composite() {
        Some((spans, _)) => (spans, false),
        None => {
            let t = parse_type(v, 0)?;
            let name_end = name(v, t.prefix_len + t.nullable_len);
            let is_constant = name_end.is_some_and(|end| v[end..].starts_with(b"::"));
            if t.prefix_len > 0 && is_constant {
                return None;
            }
            let starts_with_name = t.prefix_len + t.nullable_len == 0 && t.array_start == t.end;
            let mut spans = t.inner_spans()?;
            if let Some(end) = name_end.filter(|&end| starts_with_name && end < v.len()) {
                spans.insert(0, (0, end));
            }
            (spans, true)
        }
    };
    let mut out = Vec::with_capacity(v.len());
    let mut last = 0;
    for (start, end) in spans {
        out.extend_from_slice(&v[last..start]);
        out.extend(map_types(&v[start..end], map)?);
        last = end;
    }
    out.extend_from_slice(&v[last..]);
    Some(if is_single {
        map(&out).unwrap_or(out)
    } else {
        out
    })
}

/// TypeExpression::removeDuplicateTypes: the members of every union and
/// intersection once, in whatever order their own members are.
pub fn unique_types(v: &[u8]) -> Option<Vec<u8>> {
    let composite = parse_all(v)?.composite();
    let spans = match &composite {
        Some((spans, _)) => spans.clone(),
        None => parse_type(v, 0)?.inner_spans()?,
    };
    let mut value = Vec::with_capacity(v.len());
    let mut last = 0;
    for (start, end) in spans {
        value.extend_from_slice(&v[last..start]);
        value.extend(unique_types(&v[start..end])?);
        last = end;
    }
    value.extend_from_slice(&v[last..]);
    let (types, Some(glue)) = members(&value) else {
        return Some(value);
    };
    if composite.is_none() {
        return Some(value);
    }
    let mut seen = Vec::new();
    let mut unique = Vec::new();
    for ty in types {
        let sorted = sort_types(ty, |a, b| a.cmp(b)).unwrap_or_else(|| ty.to_vec());
        if !seen.contains(&sorted) {
            seen.push(sorted);
            unique.push(ty);
        }
    }
    Some(unique.join(&glue))
}

/// End of the single type at i.
pub fn type_end(v: &[u8], i: usize) -> Option<usize> {
    parse_type(v, i).map(|t| t.end)
}

fn parse_type(v: &[u8], i: usize) -> Option<Type> {
    for word in [&b"covariant"[..], b"contravariant"] {
        if !v[i.min(v.len())..].starts_with(word) {
            continue;
        }
        let start = skip_hspace(v, i + word.len());
        if start > i + word.len()
            && let Some(mut t) = parse_nullable(v, start)
        {
            t.prefix_len = start - i;
            return Some(t);
        }
    }
    parse_nullable(v, i)
}

fn parse_nullable(v: &[u8], i: usize) -> Option<Type> {
    if v.get(i) != Some(&b'?') {
        return parse_core(v, i);
    }
    let start = skip_hspace(v, i + 1);
    let mut t = parse_core(v, start)?;
    t.nullable_len = start - i;
    Some(t)
}

fn parse_core(v: &[u8], i: usize) -> Option<Type> {
    let mut inners = Vec::new();
    let mut end = match *v.get(i)? {
        b'(' => parenthesized(v, i, &mut inners)?,
        b'$' | b'@' => [&b"this"[..], b"self", b"static"]
            .iter()
            .find_map(|word| after_word(v, i + 1, word))?,
        b'\'' | b'"' | b'+' | b'-' | b'.' | b'0'..=b'9' => constant(v, i)?,
        _ => {
            let name_end = name(v, i)?;
            name_suffix(v, i, name_end, &mut inners).unwrap_or_else(|| {
                inners.clear();
                name_end
            })
        }
    };
    let array_start = end;
    loop {
        let open = skip_hspace(v, end);
        if v.get(open) != Some(&b'[') {
            break;
        }
        let close = skip_hspace(v, open + 1);
        if v.get(close) != Some(&b']') {
            break;
        }
        end = close + 1;
    }
    Some(Type {
        end,
        array_start,
        inners,
        ..Type::default()
    })
}

/// "(types)" or "($var|types is [not] types ? types : types)"
fn parenthesized(v: &[u8], open: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let start = skip_hspace(v, open + 1);
    let types = parse_types(v, start);
    if let Some(types) = &types {
        let close = skip_hspace(v, types.end);
        if v.get(close) == Some(&b')') {
            inners.push((start, types.end));
            return Some(close + 1);
        }
    }
    let end = if v.get(start) == Some(&b'$') {
        identifier(v, start + 1)?
    } else {
        let end = types?.end;
        inners.push((start, end));
        end
    };
    let word = skip_hspace(v, end);
    let is_end = after_word(v, word, b"is").filter(|_| word > end)?;
    let not = skip_hspace(v, is_end);
    let mut types = after_word(v, not, b"not")
        .filter(|_| not > is_end)
        .and_then(|not_end| types_after_some_space(v, not_end))
        .or_else(|| types_after_some_space(v, is_end))?;
    for separator in *b"?:" {
        inners.push(types);
        let at = skip_hspace(v, types.1);
        if v.get(at) != Some(&separator) {
            return None;
        }
        types = types_after_space(v, at + 1)?;
    }
    inners.push(types);
    let close = skip_hspace(v, types.1);
    (v.get(close) == Some(&b')')).then_some(close + 1)
}

/// A quoted string or a number.
fn constant(v: &[u8], i: usize) -> Option<usize> {
    let quote = *v.get(i)?;
    if !matches!(quote, b'\'' | b'"') {
        return number(v, i);
    }
    let mut j = i + 1;
    while let Some(&c) = v.get(j) {
        if c == quote {
            return Some(j + 1);
        }
        j += 1 + usize::from(c == b'\\');
    }
    None
}

/// End of digits that "_" may group.
fn digits(v: &[u8], i: usize, is_digit: fn(&u8) -> bool) -> Option<usize> {
    let skip = |from: usize| {
        from + v
            .get(from..)
            .unwrap_or_default()
            .iter()
            .take_while(|&c| is_digit(c))
            .count()
    };
    let mut end = skip(i);
    if end == i {
        return None;
    }
    while v.get(end) == Some(&b'_') {
        let next = skip(end + 1);
        if next == end + 1 {
            break;
        }
        end = next;
    }
    Some(end)
}

fn number(v: &[u8], i: usize) -> Option<usize> {
    let skip_sign = |at: usize| at + usize::from(matches!(v.get(at), Some(b'+' | b'-')));
    let start = skip_sign(i);
    if v.get(start) == Some(&b'0') {
        let is_digit: Option<fn(&u8) -> bool> =
            match v.get(start + 1).map(|c| c.to_ascii_lowercase()) {
                Some(b'b') => Some(|c| matches!(c, b'0' | b'1')),
                Some(b'o') => Some(|c| matches!(c, b'0'..=b'7')),
                Some(b'x') => Some(u8::is_ascii_hexdigit),
                _ => None,
            };
        if let Some(end) = is_digit.and_then(|is_digit| digits(v, start + 2, is_digit)) {
            return Some(end);
        }
    }
    let whole = digits(v, start, u8::is_ascii_digit);
    let mut end = whole.unwrap_or(start);
    if v.get(end) == Some(&b'.') {
        match digits(v, end + 1, u8::is_ascii_digit) {
            Some(fraction) => end = fraction,
            None => {
                whole?;
                end += 1;
            }
        }
    } else {
        whole?;
    }
    if matches!(v.get(end), Some(b'e' | b'E'))
        && let Some(exponent) = digits(v, skip_sign(end + 1), u8::is_ascii_digit)
    {
        end = exponent;
    }
    Some(end)
}

pub fn identifier(v: &[u8], i: usize) -> Option<usize> {
    let is_part = |c: &u8| *c >= 0x80 || *c == b'_' || c.is_ascii_alphanumeric();
    v.get(i).filter(|c| is_part(c))?;
    if char_at(v, i).is_some_and(char::is_numeric) && (i == 0 || v[i - 1] != b'*') {
        return None;
    }
    Some(i + v[i..].iter().take_while(|&c| is_part(c)).count())
}

/// Identifiers joined with "\" or "-".
pub fn name(v: &[u8], i: usize) -> Option<usize> {
    let mut end = identifier(v, i + usize::from(v.get(i) == Some(&b'\\')))?;
    while matches!(v.get(end), Some(b'\\' | b'-')) {
        let Some(next) = identifier(v, end + 1) else {
            break;
        };
        end = next;
    }
    Some(end)
}

/// What makes the name an array shape, a callable, a generic or a constant.
fn name_suffix(v: &[u8], start: usize, name_end: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let at = skip_hspace(v, name_end);
    match v.get(at) {
        Some(b'{')
            if [&b"array"[..], b"list", b"object"]
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&v[start..name_end])) =>
        {
            array_shape(v, at + 1, inners)
        }
        Some(b'(') => callable(v, at + 1, inners),
        Some(b'<') => {
            let mut callable_inners = Vec::new();
            if let Some(end) = templated_callable(v, name_end, &mut callable_inners) {
                *inners = callable_inners;
                return Some(end);
            }
            generic(v, at + 1, inners)
        }
        _ if v[name_end..].starts_with(b"::") => {
            let skip_star = |at: usize| at + usize::from(v.get(at) == Some(&b'*'));
            let mut end = skip_star(name_end + 2);
            while let Some(next) = identifier(v, end) {
                end = skip_star(next);
            }
            Some(end)
        }
        _ => Some(name_end),
    }
}

fn generic(v: &[u8], i: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let mut start = skip_space_and_stars(v, i);
    let mut end = parse_types(v, start)?.end;
    loop {
        inners.push((start, end));
        let comma = skip_hspace(v, end);
        if v.get(comma) != Some(&b',') {
            break;
        }
        start = skip_space_and_stars(v, comma + 1);
        match parse_types(v, start) {
            Some(types) => end = types.end,
            None => {
                end = comma + 1;
                break;
            }
        }
    }
    let close = skip_space_and_stars(v, end);
    (v.get(close) == Some(&b'>')).then_some(close + 1)
}

fn shape_entry(v: &[u8], i: usize, inners: &mut Vec<Span>) -> Option<usize> {
    if let Some(key) = constant(v, i).or_else(|| name(v, i)) {
        let mut colon = skip_hspace(v, key);
        if v.get(colon) == Some(&b'?') {
            colon = skip_hspace(v, colon + 1);
        }
        if v.get(colon) == Some(&b':')
            && let Some(span) = types_after_space(v, colon + 1)
        {
            inners.push(span);
            return Some(span.1);
        }
    }
    let end = parse_types(v, i)?.end;
    inners.push((i, end));
    Some(end)
}

fn array_shape(v: &[u8], i: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let mut end = skip_space_and_stars(v, i);
    if let Some(first) = shape_entry(v, end, inners) {
        let mut entries_end = first;
        let mut has_trailing_comma = false;
        loop {
            let comma = skip_hspace(v, entries_end);
            if v.get(comma) != Some(&b',') {
                break;
            }
            let next = skip_space_and_stars(v, comma + 1);
            match shape_entry(v, next, inners) {
                Some(next_end) => entries_end = next_end,
                None => {
                    entries_end = comma + 1;
                    has_trailing_comma = true;
                    break;
                }
            }
        }
        // "..." needs a comma before it
        if !has_trailing_comma && v[skip_hspace(v, entries_end)..].starts_with(b"...") {
            inners.clear();
        } else {
            end = entries_end;
        }
    }
    let dots = skip_hspace(v, end);
    if v[dots..].starts_with(b"...") {
        end = dots + 3;
        let open = skip_hspace(v, end);
        if v.get(open) == Some(&b'<') {
            let key = types_after_space(v, open + 1)?;
            inners.push(key);
            let mut close = skip_hspace(v, key.1);
            if v.get(close) == Some(&b',') {
                let value = types_after_space(v, close + 1)?;
                inners.push(value);
                close = skip_hspace(v, value.1);
            }
            if v.get(close) != Some(&b'>') {
                return None;
            }
            end = close + 1;
        }
    }
    let close = skip_space_and_stars(v, end);
    (v.get(close) == Some(&b'}')).then_some(close + 1)
}

/// The arguments, after the "(", and the return type of a callable.
fn callable(v: &[u8], i: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let mut close = skip_hspace(v, i);
    let mut argument = types_after_space(v, i);
    while let Some(span) = argument {
        inners.push(span);
        let mut end = span.1;
        for sign in [&b"&"[..], b"...", b"$", b"="] {
            let at = skip_hspace(v, end);
            if !v[at..].starts_with(sign) {
                continue;
            }
            if sign == b"$" {
                end = identifier(v, at + 1).unwrap_or(end);
            } else {
                end = at + sign.len();
            }
        }
        close = skip_hspace(v, end);
        if v.get(close) != Some(&b',') {
            break;
        }
        argument = types_after_space(v, close + 1);
        if argument.is_none() {
            close = skip_hspace(v, close + 1);
        }
    }
    if v.get(close) != Some(&b')') {
        return None;
    }
    let colon = skip_hspace(v, close + 1);
    if v.get(colon) == Some(&b':') {
        let start = skip_hspace(v, colon + 1);
        if let Some(end) = type_end(v, start) {
            inners.push((start, end));
            return Some(end);
        }
    }
    Some(close + 1)
}

/// End of the callable whose name ends at name_end, with or without a template.
pub fn callable_end(v: &[u8], name_end: usize) -> Option<usize> {
    templated_callable(v, name_end, &mut Vec::new())
}

fn templated_callable(v: &[u8], name_end: usize, inners: &mut Vec<Span>) -> Option<usize> {
    let mut at = skip_hspace(v, name_end);
    if v.get(at) == Some(&b'<') {
        at = skip_hspace(v, template(v, at + 1, inners)?);
    }
    if v.get(at) != Some(&b'(') {
        return None;
    }
    callable(v, at + 1, inners)
}

/// "<T, U of types = types>", after its "<"
fn template(v: &[u8], mut i: usize, inners: &mut Vec<Span>) -> Option<usize> {
    loop {
        let mut end = identifier(v, skip_hspace(v, i))?;
        let word = skip_hspace(v, end);
        let word_end = after_word(v, word, b"of")
            .or_else(|| after_word(v, word, b"as"))
            .filter(|_| word > end);
        if let Some(bound) = word_end.and_then(|at| types_after_some_space(v, at)) {
            inners.push(bound);
            end = bound.1;
        }
        let equals = skip_hspace(v, end);
        if v.get(equals) == Some(&b'=')
            && let Some(default) = types_after_space(v, equals + 1)
        {
            inners.push(default);
            end = default.1;
        }
        let at = skip_hspace(v, end);
        if v.get(at) != Some(&b',') {
            return (v.get(at) == Some(&b'>')).then_some(at + 1);
        }
        i = at + 1;
    }
}

/// The members and glue of v; v itself when it is a single type.
pub fn members(v: &[u8]) -> (Vec<&[u8]>, Option<u8>) {
    match parse_all(v).and_then(|types| types.composite()) {
        Some((spans, glue)) => (
            spans.iter().map(|&(start, end)| &v[start..end]).collect(),
            Some(glue),
        ),
        None => (vec![v], None),
    }
}

/// TypeExpression::sortTypes: sorts the members of every union and
/// intersection, inner ones first.
pub fn sort_types(v: &[u8], compare: fn(&[u8], &[u8]) -> Ordering) -> Option<Vec<u8>> {
    sort_types_by(v, &compare)
}

/// sort_types with a comparison that reads options.
pub fn sort_types_by(v: &[u8], compare: &dyn Fn(&[u8], &[u8]) -> Ordering) -> Option<Vec<u8>> {
    let Some((spans, _)) = parse_all(v)?.composite() else {
        let inners = parse_type(v, 0)?.inner_spans()?;
        return sort_spans(v, &inners, compare);
    };
    let value = sort_spans(v, &spans, compare)?;
    let (members, glue) = members(&value);
    let glue = glue?;
    let mut sorted = members.clone();
    sorted.sort_by(|a, b| compare(a, b));
    if sorted == members {
        return Some(value);
    }
    Some(sorted.join(&glue))
}

fn sort_spans(
    v: &[u8],
    spans: &[Span],
    compare: &dyn Fn(&[u8], &[u8]) -> Ordering,
) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(v.len());
    let mut last = 0;
    for &(start, end) in spans {
        out.extend_from_slice(&v[last..start]);
        out.extend(sort_types_by(&v[start..end], compare)?);
        last = end;
    }
    out.extend_from_slice(&v[last..]);
    Some(out)
}

/// Like map_types, but map gets unions and intersections too, and no names of
/// generics, callables and shapes.
pub fn map_types_and_unions(v: &[u8], map: &dyn Fn(&[u8]) -> Vec<u8>) -> Option<Vec<u8>> {
    let spans = match parse_all(v)?.composite() {
        Some((spans, _)) => spans,
        None => parse_type(v, 0)?.inner_spans()?,
    };
    let mut out = Vec::with_capacity(v.len());
    let mut last = 0;
    for (start, end) in spans {
        out.extend_from_slice(&v[last..start]);
        out.extend(map_types_and_unions(&v[start..end], map)?);
        last = end;
    }
    out.extend_from_slice(&v[last..]);
    Some(map(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(v: &str) -> String {
        String::from_utf8(sort_types(v.as_bytes(), |a, b| a.cmp(b)).unwrap()).unwrap()
    }

    #[test]
    fn parses_whole_types() {
        for v in [
            "int|string",
            "?Foo",
            "array<int, list<string>>",
            "array{a: int, b?: 'x', ...<string, int>}",
            "callable(int $a, string ...$b): void",
            "callable<T of int = 1>(T): T",
            "($a is not int ? string : null)",
            "Foo::BAR_*",
            "covariant Foo",
            "-1.5e3",
            "int [] []",
        ] {
            assert_eq!(type_end(v.as_bytes(), 0).map(|end| &v[end..]), {
                Some(if v == "int|string" { "|string" } else { "" })
            });
        }
        assert_eq!(parse_types(b"int | string text", 0).unwrap().end, 12);
        assert!(parse_types(b"*", 0).is_none());
    }

    #[test]
    fn survives_deep_nesting() {
        let open = [b'('; 2000];
        assert!(parse_types(&open[..200], 0).is_none());
    }

    #[test]
    fn sorts_inner_types_first() {
        assert_eq!(sorted("b|array<d|c>|a"), "a|array<c|d>|b");
        assert_eq!(sorted("c&b|a"), "a|b&c");
        assert_eq!(sorted("callable(b|a): (d|c)"), "callable(a|b): (c|d)");
    }
}
