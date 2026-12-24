use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes the type of a parameter that defaults to null nullable: "int $a = null" -> "?int $a = null".
/// Without use_nullable_type_declaration it drops the null from the type.
#[derive(Clone, Copy)]
pub struct NullableTypeDeclarationForDefaultNullValue {
    pub use_nullable_type_declaration: bool,
}

impl Default for NullableTypeDeclarationForDefaultNullValue {
    fn default() -> Self {
        NullableTypeDeclarationForDefaultNullValue {
            use_nullable_type_declaration: true,
        }
    }
}

impl Fixer for NullableTypeDeclarationForDefaultNullValue {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NullableTypeDeclarationForDefaultNullValueFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let option = options.get("use_nullable_type_declaration");
        if let Some(v) = option.and_then(Value::as_bool) {
            f.use_nullable_type_declaration = v;
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"null")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::Variable
                || !defaults_to_null(s, i)
                || s.enclosing_parameter_list(i).is_none()
            {
                continue;
            }
            let mut end = s.prev_non_whitespace(i);
            if let Some(reference) = end.filter(|_| s.is_punct(end, b"&")) {
                end = s.prev_non_whitespace(reference);
            }
            let Some((start, end)) = end.and_then(|end| Some((type_start(s, end)?, end))) else {
                continue;
            };
            changed |= if self.use_nullable_type_declaration {
                make_nullable(s, start, end)
            } else {
                remove_nullable(s, start, end)
            };
        }
        changed
    }
}

/// The type in start..=end without its trivia, in lowercase.
fn type_name(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    let name: Vec<&[u8]> = s.tokens()[start..=end]
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| t.value.as_slice())
        .collect();
    name.concat().to_ascii_lowercase()
}

/// Drops the "?" or the null of the type in start..=end, unless it is the type
/// of a promoted property.
fn remove_nullable(s: &mut Stream, start: usize, end: usize) -> bool {
    let name = type_name(s, start, end);
    let bare = name.strip_prefix(b"?").unwrap_or(&name);
    let is_promoted = s.prev_meaningful(start).is_some_and(|p| {
        s.kind(p) == Kind::Keyword
            && [
                &b"public"[..],
                b"private",
                b"protected",
                b"readonly",
                b"static",
                b"var",
                b"public(set)",
                b"protected(set)",
                b"private(set)",
            ]
            .iter()
            .any(|modifier| s.at(p).value.eq_ignore_ascii_case(modifier))
    });
    let is_nullable =
        name.starts_with(b"?") || name.split(|&c| c == b'|').any(|member| member == b"null");
    if bare == b"mixed" || bare == b"null" || is_promoted || !is_nullable {
        return false;
    }
    if name.contains(&b'|') || name.contains(&b'&') {
        remove_null(s, start, end, &name);
    } else {
        s.remove_at(start);
        if s.kind(start) == Kind::Whitespace {
            s.remove_at(start);
        }
    }
    true
}

/// Drops the null and its "|" from the union, then the parentheses of a group
/// that is left alone.
fn remove_null(s: &mut Stream, start: usize, mut end: usize, name: &[u8]) {
    let is_null =
        |j: &usize| s.kind(*j) == Kind::Ident && s.at(*j).value.eq_ignore_ascii_case(b"null");
    let Some(null) = (start..=end).find(is_null) else {
        return;
    };
    let is_space = |s: &Stream, j: usize| j < s.len() && s.kind(j) == Kind::Whitespace;
    let (mut lo, mut hi) = (null, null);
    if null == start {
        if is_space(s, hi + 1) {
            hi += 1;
        }
        if let Some(n) = s
            .next_meaningful(null)
            .filter(|&n| n <= end && s.at(n).value == b"|")
        {
            hi = n;
            if is_space(s, hi + 1) {
                hi += 1;
            }
        }
    } else {
        if lo > start && is_space(s, lo - 1) {
            lo -= 1;
        }
        if let Some(p) = s
            .prev_meaningful(null)
            .filter(|&p| p >= start && s.at(p).value == b"|")
        {
            lo = p;
            if lo > start && is_space(s, lo - 1) {
                lo -= 1;
            }
        }
    }
    s.replace_range(lo, hi, Vec::new());
    end -= hi - lo + 1;
    if !name.contains(&b'&') || name.iter().filter(|&&c| c == b'|').count() != 1 {
        return;
    }
    if let Some(close) = (start..=end).rev().find(|&j| s.is_punct(Some(j), b")")) {
        s.remove_at(close);
        if close > start && is_space(s, close - 1) {
            s.remove_at(close - 1);
        }
    }
    if let Some(open) = (start..=end.min(s.len() - 1)).find(|&j| s.is_punct(Some(j), b"(")) {
        s.remove_at(open);
        if is_space(s, open) {
            s.remove_at(open);
        }
    }
}

/// Adds null to the type in start..=end, unless it is part of it.
pub(super) fn make_nullable(s: &mut Stream, start: usize, end: usize) -> bool {
    let name = type_name(s, start, end);
    let accepts_null = name.starts_with(b"?")
        || name == b"mixed"
        || name.split(|&c| c == b'|').any(|member| member == b"null");
    if accepts_null {
        return false;
    }
    let is_union = name.contains(&b'|');
    let is_intersection = !is_union && name.contains(&b'&');
    let punct = |v: &[u8]| Token::new(Kind::Punct, v);
    if is_union || is_intersection {
        let mut null = vec![punct(b"|"), Token::new(Kind::Ident, b"null")];
        if is_intersection {
            null.insert(0, punct(b")"));
        }
        s.insert_slice_at(end + 1, null);
    }
    if !is_union {
        s.insert_at(start, punct(if is_intersection { b"(" } else { b"?" }));
    }
    true
}

fn defaults_to_null(s: &Stream, variable: usize) -> bool {
    let equals = s.next_non_whitespace(variable);
    let null = equals
        .filter(|_| s.is_punct(equals, b"="))
        .and_then(|equals| s.next_non_whitespace(equals));
    null.is_some_and(|null| {
        s.kind(null) == Kind::Ident
            && s.at(null).value.eq_ignore_ascii_case(b"null")
            && s.is_any_punct(s.next_non_whitespace(null), &[b",", b")"])
    })
}

/// The first token of the type that ends at end.
pub(super) fn type_start(s: &Stream, end: usize) -> Option<usize> {
    let mut start = if s.is_punct(Some(end), b")") {
        group_open(s, end)?
    } else {
        Some(end).filter(|&end| s.is_type_name(end))?
    };
    while let Some(prev) = s.prev_non_whitespace(start) {
        if s.is_type_part(prev) {
            start = prev;
        } else if let Some(open) = group_open(s, prev) {
            start = open;
        } else {
            break;
        }
    }
    Some(start)
}

/// The "(" of the "(A&B)" that ends at close.
fn group_open(s: &Stream, close: usize) -> Option<usize> {
    let open = s
        .match_backward(close)
        .filter(|_| s.is_punct(Some(close), b")"))?;
    let mut inner = open + 1..close;
    let is_type = inner.clone().all(|k| {
        s.kind(k) == Kind::Whitespace
            || s.is_type_name(k)
            || s.is_any_punct(Some(k), &[b"&", b"\\"])
    });
    (is_type && inner.any(|k| s.is_punct(Some(k), b"&"))).then_some(open)
}
