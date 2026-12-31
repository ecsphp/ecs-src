use crate::calls::{block_end, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Returns a value instead of a variable that only holds it:
/// "$a = 1; return $a;" -> "return 1;". Leaves values that end with "}" alone.
/// With skip_named_var_tags an assignment under a "@var" that names a
/// variable stays.
#[derive(Clone, Copy, Default)]
pub struct ReturnAssignment {
    pub skip_named_var_tags: bool,
}

impl Fixer for ReturnAssignment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ReturnNotation/ReturnAssignmentFixer.php")
    }

    fn priority(&self) -> i32 {
        -15
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let (mut function, mut ret, mut variable) = (false, false, false);
        for t in s.tokens() {
            match t.kind {
                Kind::Variable => variable = true,
                Kind::Keyword if t.value.eq_ignore_ascii_case(b"function") => function = true,
                Kind::Keyword if t.value.eq_ignore_ascii_case(b"return") => ret = true,
                _ => {}
            }
            if function && ret && variable {
                return true;
            }
        }
        false
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("skip_named_var_tags").and_then(Value::as_bool) {
            f.skip_named_var_tags = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 1 < s.len() {
            i += 1;
            if !s.is_keyword(Some(i), b"function") || s.is_punct(s.next_meaningful(i), b"&") {
                continue;
            }
            let Some((open, mut close)) = body(s, i) else {
                continue;
            };
            loop {
                let added = fix_function(s, i, open, close, self.skip_named_var_tags);
                if added == 0 {
                    break;
                }
                changed = true;
                close += added;
            }
            i = close;
        }
        s.clear_empty_tokens();
        changed
    }
}

/// The braces of the function at i; None when it is abstract.
fn body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = s.next_punct(i, &[b"{", b";"])?;
    Some((open, s.match_forward(open)?))
}

/// Fixes the function and the ones in it. Returns how many tokens it added.
fn fix_function(
    s: &mut Stream,
    function: usize,
    open: usize,
    mut close: usize,
    skip_named_var_tags: bool,
) -> usize {
    let mut added = 0;
    let mut returns = Vec::new();
    let mut is_risky = (function..open).any(|i| s.is_punct(Some(i), b"&"));
    let mut i = open;
    while i + 1 < close {
        i += 1;
        if s.is_keyword(Some(i), b"function") {
            let Some((nested_open, nested_close)) = body(s, i) else {
                continue;
            };
            let nested = fix_function(s, i, nested_open, nested_close, skip_named_var_tags);
            i = nested_close + nested;
            close += nested;
            added += nested;
        } else if s.is_keyword(Some(i), b"return") {
            returns.push(i);
        } else {
            is_risky = is_risky || can_change_variables(s, i);
        }
    }
    if !is_risky {
        for &i in returns.iter().rev() {
            added += fix_return(s, i, open, close, skip_named_var_tags).unwrap_or(0);
        }
    }
    added
}

/// The token at i can read or change variables in a way that is hard to see.
fn can_change_variables(s: &Stream, i: usize) -> bool {
    const KEYWORDS: &[&[u8]] = &[
        b"global",
        b"include",
        b"include_once",
        b"require",
        b"require_once",
    ];
    const SUPER_GLOBALS: &[&[u8]] = &[
        b"$GLOBALS",
        b"$_SERVER",
        b"$_GET",
        b"$_POST",
        b"$_REQUEST",
        b"$_SESSION",
        b"$_ENV",
        b"$_COOKIE",
        b"$_FILES",
    ];
    let t = s.at(i);
    match t.kind {
        Kind::Punct => t.value == b"&",
        Kind::Ident => t.value.eq_ignore_ascii_case(b"eval"),
        Kind::Variable => {
            t.value == b"$"
                || SUPER_GLOBALS
                    .iter()
                    .any(|v| t.value.eq_ignore_ascii_case(v))
        }
        Kind::Keyword if s.is_keyword(Some(i), b"static") => {
            !s.is_keyword(s.next_meaningful(i), b"function")
        }
        Kind::Keyword => s.is_any_keyword(Some(i), KEYWORDS),
        _ => false,
    }
}

fn fix_return(
    s: &mut Stream,
    keyword: usize,
    open: usize,
    close: usize,
    skip_named_var_tags: bool,
) -> Option<usize> {
    let variable = s
        .next_meaningful(keyword)
        .filter(|&i| s.kind(i) == Kind::Variable)?;
    let end = s
        .next_meaningful(variable)
        .filter(|&i| s.is_punct(Some(i), b";") || s.kind(i) == Kind::CloseTag)?;
    let semicolon = s
        .prev_meaningful(keyword)
        .filter(|&i| s.is_punct(Some(i), b";"))?;
    let mut value_end = semicolon;
    while let Some(i) = s
        .prev_meaningful(value_end)
        .filter(|&i| s.is_punct(Some(i), b")"))
    {
        value_end = s.match_backward(i)?;
    }
    let equal = (0..value_end)
        .rev()
        .find(|&i| s.kind(i) == Kind::OpenTag || s.is_any_punct(Some(i), &[b"=", b";", b"{", b"}"]))
        .and_then(|i| match s.is_punct(Some(i), b"}") {
            true => s.prev_meaningful(definition_start(s, i)?),
            false => Some(i),
        })
        .filter(|&i| s.is_punct(Some(i), b"="))?;
    let assigned = s
        .prev_meaningful(equal)
        .filter(|&i| s.at(i).is(Kind::Variable, &s.at(variable).value))?;
    let before = s.prev_meaningful(assigned);
    if !s.is_any_punct(before, &[b";", b"{", b"}"])
        || has_weak_operator(s, equal, semicolon)
        || (skip_named_var_tags && has_named_var_tag(s, assigned, open))
        || is_used_after_try(s, variable, open, close)
    {
        return None;
    }
    Some(replace(s, assigned, equal, keyword, end))
}

/// The start of the closure, anonymous class or match that ends at close.
fn definition_start(s: &Stream, close: usize) -> Option<usize> {
    let open = s.match_backward(close)?;
    let mut before = s.prev_meaningful(open)?;
    if s.is_punct(Some(before), b")") {
        let mut word = s.prev_meaningful(s.match_backward(before)?)?;
        if s.is_keyword(Some(word), b"use") {
            let end = s.prev_meaningful(word)?;
            word = s.prev_meaningful(s.match_backward(end)?)?;
        }
        if s.is_punct(Some(word), b"&") {
            word = s.prev_meaningful(word)?;
        }
        if s.is_keyword(Some(word), b"function") {
            let is_static = |&i: &usize| s.is_keyword(Some(i), b"static");
            return s.prev_meaningful(word).filter(is_static).or(Some(word));
        }
        if s.at(word).value.eq_ignore_ascii_case(b"match") {
            return Some(word);
        }
        before = word;
    } else {
        while s.kind(before) == Kind::Ident
            || s.is_any_punct(Some(before), &[b",", b"\\"])
            || s.is_any_keyword(Some(before), &[b"implements", b"extends"])
        {
            before = s.prev_meaningful(before)?;
        }
        if s.is_punct(Some(before), b")") {
            before = s.prev_meaningful(s.match_backward(before)?)?;
        }
    }
    let is_class = s.is_keyword(Some(before), b"class") && s.is_anonymous_class(before);
    (0..before)
        .rev()
        .find(|&i| is_class && s.is_keyword(Some(i), b"new"))
}

/// The last doc comment of the function before the assignment has a "@var",
/// "@psalm-var" or "@phpstan-var" that names a variable.
fn has_named_var_tag(s: &Stream, assigned: usize, open: usize) -> bool {
    let Some(doc) = (open + 1..assigned)
        .rev()
        .find(|&i| s.kind(i) == Kind::DocComment)
    else {
        return false;
    };
    let is_word = |c: Option<&u8>| c.is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric());
    s.at(doc).value.split(|&c| c == b'@').skip(1).any(|tag| {
        let name = tag.strip_prefix(b"psalm-").unwrap_or(tag);
        let name = name.strip_prefix(b"phpstan-").unwrap_or(name);
        name.strip_prefix(b"var")
            .filter(|rest| !is_word(rest.first()))
            .is_some_and(|rest| {
                rest.windows(2).any(|pair| {
                    pair[0] == b'$' && (pair[1] == b'_' || pair[1].is_ascii_alphabetic())
                })
            })
    })
}

/// "$a = $b or $c" assigns $b only.
pub(super) fn has_weak_operator(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start;
    while i < end {
        if s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]) {
            return true;
        }
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    false
}

/// A catch or finally block of the last try before the variable, or of one
/// around it, reads the variable.
pub(super) fn is_used_after_try(s: &Stream, variable: usize, open: usize, close: usize) -> bool {
    let mut is_last = true;
    (open + 1..variable)
        .rev()
        .filter(|&i| s.is_keyword(Some(i), b"try"))
        .any(|i| {
            let end = s.next_punct(i, &[b"{"]).and_then(|o| s.match_forward(o));
            let is_relevant = is_last || end.is_some_and(|end| end > variable);
            is_last = false;
            is_relevant
                && end.is_some_and(|end| is_used_in_handlers(s, end, &s.at(variable).value, close))
        })
}

fn is_used_in_handlers(s: &Stream, try_end: usize, name: &[u8], close: usize) -> bool {
    let mut end = try_end;
    while let Some(i) = s
        .next_meaningful(end)
        .filter(|&i| i < close && s.is_any_keyword(Some(i), &[b"catch", b"finally"]))
    {
        let Some(open) = s.next_punct(i, &[b"{"]) else {
            return false;
        };
        let Some(block_end) = s.match_forward(open) else {
            return false;
        };
        if (open..block_end).any(|i| s.at(i).is(Kind::Variable, name)) {
            return true;
        }
        end = block_end;
    }
    false
}

/// Moves the return to the assignment. Returns how many tokens it added.
fn replace(s: &mut Stream, assigned: usize, equal: usize, keyword: usize, end: usize) -> usize {
    let is_space = |s: &Stream, i: usize| s.kind(i) == Kind::Whitespace;
    let indent = is_space(s, assigned - 1).then(|| s.at(assigned - 1).value.to_vec());
    if s.is_punct(Some(end), b";") {
        s.clear_and_merge_space(end);
    }
    for i in keyword..end {
        clear_code(s, i);
    }
    if is_space(s, keyword - 1) {
        let v = &s.at(keyword - 1).value;
        let last_line = v.iter().rposition(|&c| c == b'\n');
        let v = last_line.map_or(b" ".to_vec(), |n| v[n..].to_vec());
        s.set_value(keyword - 1, v);
    }
    for i in assigned..=equal {
        clear_code(s, i);
    }
    s.insert_at(assigned, Token::new(Kind::Keyword, b"return"));
    if let Some(indent) = indent
        && is_space(s, assigned - 1)
    {
        s.set_value(assigned - 1, indent);
    }
    let next = (assigned + 1..s.len()).find(|&i| !s.at(i).value.is_empty());
    match next.filter(|&i| !is_space(s, i)) {
        Some(i) => {
            s.insert_at(i, space());
            2
        }
        None => 1,
    }
}

/// Comments stay, and the space after them.
fn clear_code(s: &mut Stream, i: usize) {
    let is_after_comment = s.kind(i) == Kind::Whitespace
        && s.prev_non_whitespace(i)
            .is_some_and(|p| s.at(p).is_comment());
    if !s.at(i).is_comment() && !is_after_comment {
        s.clear_and_merge_space(i);
    }
}
