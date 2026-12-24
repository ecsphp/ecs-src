use super::slevomat_reference_spacing::opens_parameters;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::string_end;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, split_binary_prefix};

/// Removes the variable of a catch that nothing reads: "catch (A $e)" -> "catch (A)".
#[derive(Clone, Copy, Default)]
pub struct RequireNonCapturingCatch {
    pub disabled: bool,
}

impl Fixer for RequireNonCapturingCatch {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Exceptions\RequireNonCapturingCatchSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Exceptions/RequireNonCapturingCatchSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("enable").and_then(Value::as_bool) {
            rule.disabled = !v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.disabled {
            return false;
        }
        if !(0..s.len()).any(|i| s.is_keyword(Some(i), b"catch")) {
            return false;
        }
        let functions = function_bodies(s);
        let unused: Vec<(usize, usize)> = (0..s.len())
            .filter(|&i| s.is_keyword(Some(i), b"catch"))
            .filter_map(|i| unused_variable(s, &functions, i))
            .collect();
        for &(variable, close) in unused.iter().rev() {
            remove_variable(s, variable, close);
        }
        if !unused.is_empty() {
            relex(s);
        }
        !unused.is_empty()
    }
}

/// The variable of the catch at i and the ")" after it, when nothing reads it.
fn unused_variable(
    s: &Stream,
    functions: &[Option<usize>],
    catch: usize,
) -> Option<(usize, usize)> {
    let (open, close) = parentheses(s, catch)?;
    let variable = (open..close).find(|&j| is_variable(s, j))?;
    let name = s.at(variable).value.as_slice();
    let (body, body_end) = block(s, catch)?;
    let reads = |start, end| is_read(s, functions, start, end, name);
    if reads(body, body_end) {
        return None;
    }
    let mut end = body_end;
    while let Some(next) = s.next_meaningful(end)
        && s.is_any_keyword(Some(next), &[b"catch", b"finally"])
        && let Some((open, close)) = block(s, next)
    {
        if s.is_keyword(Some(next), b"finally") && reads(open, close) {
            return None;
        }
        end = close;
    }
    let scope_end = functions[end]
        .and_then(|open| s.match_forward(open))
        .unwrap_or(s.len() - 1);
    if reads(end, scope_end) || is_read_by_next_loop(s, functions, catch, name) {
        return None;
    }
    Some((variable, close))
}

fn parentheses(s: &Stream, catch: usize) -> Option<(usize, usize)> {
    let open = s
        .next_meaningful(catch)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    Some((open, s.match_forward(open)?))
}

/// The braces of the catch or finally at i.
fn block(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let before = match s.is_keyword(Some(i), b"catch") {
        true => parentheses(s, i)?.1,
        false => i,
    };
    let open = s
        .next_meaningful(before)
        .filter(|&n| s.is_punct(Some(n), b"{"))?;
    Some((open, s.match_forward(open)?))
}

fn is_variable(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Variable && s.at(i).value != b"$"
}

/// For each token the "{" of the innermost function or closure around it.
fn function_bodies(s: &Stream) -> Vec<Option<usize>> {
    let mut out = Vec::with_capacity(s.len());
    // the braces around the token, with the function body they are in
    let mut outer = Vec::new();
    let mut current = None;
    for i in 0..s.len() {
        if s.is_punct(Some(i), b"}") {
            current = outer.pop().flatten();
        }
        out.push(current);
        if s.is_punct(Some(i), b"{") {
            outer.push(current);
            if s.is_keyword(s.brace_owner(i), b"function") {
                current = Some(i);
            }
        }
    }
    out
}

/// The variable is read between start and end, in the function start is in. A
/// string can name it in any function.
fn is_read(s: &Stream, functions: &[Option<usize>], start: usize, end: usize, name: &[u8]) -> bool {
    let first = start + 1;
    let mut catch_end = None;
    let mut i = first;
    while i <= end && i < s.len() {
        let t = s.at(i);
        let is_same_function = functions[i] == functions[first];
        if let Some(tail) = string_end(s, i) {
            let parts: Vec<&[u8]> = s.tokens()[i..=tail]
                .iter()
                .map(|t| t.value.as_slice())
                .collect();
            if is_named_in(&parts.concat(), name) {
                return true;
            }
            i = tail;
        } else if t.is_literal() && t.starts_heredoc() {
            let label = &split_binary_prefix(&t.value).1[3..];
            let is_nowdoc = label.iter().find(|c| !matches!(c, b' ' | b'\t')) == Some(&b'\'');
            if !is_nowdoc && is_named_in(&t.value, name) {
                return true;
            }
        } else if s.is_keyword(Some(i), b"catch") {
            catch_end = parentheses(s, i).map(|(_, close)| close);
        } else if is_same_function
            && (is_variable(s, i)
                && t.value == name
                && catch_end.is_none_or(|close| close < i)
                && !is_parameter(s, i)
                || reads_by_name(s, i, name))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// "compact('e')" and "get_defined_vars()"
fn reads_by_name(s: &Stream, i: usize, name: &[u8]) -> bool {
    let t = s.at(i);
    if t.kind != Kind::Ident {
        return false;
    }
    let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"(")) else {
        return false;
    };
    if t.value.eq_ignore_ascii_case(b"get_defined_vars") {
        return true;
    }
    t.value.eq_ignore_ascii_case(b"compact")
        && s.match_forward(open).is_some_and(|close| {
            s.tokens()[open..close].iter().any(|t| {
                t.is_literal() && t.value.len() > 2 && t.value[1..t.value.len() - 1] == name[1..]
            })
        })
}

/// The innermost parentheses around i are those of the parameters of a function.
fn is_parameter(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b")") {
            depth += 1;
        } else if s.is_punct(Some(j), b"(") {
            if depth == 0 {
                return opens_parameters(s, j);
            }
            depth -= 1;
        }
    }
    false
}

/// "$name" or "${name", but not "$names"
fn is_named_in(text: &[u8], name: &[u8]) -> bool {
    let in_braces = [b"${", &name[1..]].concat();
    [name, &in_braces].iter().any(|pattern| {
        let is_word = |c: &u8| *c == b'_' || c.is_ascii_alphanumeric();
        (0..text.len()).any(|i| {
            text[i..].starts_with(pattern) && !text.get(i + pattern.len()).is_some_and(is_word)
        })
    })
}

/// A loop around the catch reads what the catch of its last run left, unless
/// the first thing it does is to set the variable.
fn is_read_by_next_loop(
    s: &Stream,
    functions: &[Option<usize>],
    catch: usize,
    name: &[u8],
) -> bool {
    let body = functions[catch].map_or(0, |open| open + 1);
    let mut depth = 0;
    for i in (body..catch).rev() {
        if s.is_punct(Some(i), b"}") {
            depth += 1;
        } else if s.is_punct(Some(i), b"{") && depth > 0 {
            depth -= 1;
        } else if s.is_punct(Some(i), b"{")
            && let Some(owner) = s.brace_owner(i)
            && s.is_any_keyword(Some(owner), &[b"while", b"for", b"foreach", b"do"])
            && starts_with_read(s, functions, owner, catch, name)
        {
            return true;
        }
    }
    false
}

/// The first use of the variable from start to end, other than by a catch that
/// sets it, is no assignment.
fn starts_with_read(
    s: &Stream,
    functions: &[Option<usize>],
    start: usize,
    end: usize,
    name: &[u8],
) -> bool {
    let mut i = start;
    while i < end {
        if s.is_keyword(Some(i), b"catch")
            && let Some((open, close)) = parentheses(s, i)
            && (open..close).any(|j| is_variable(s, j) && s.at(j).value == name)
            && let Some((_, body_end)) = block(s, i)
        {
            i = body_end;
        } else if is_variable(s, i)
            && s.at(i).value == name
            && functions[i] == functions[end]
            && !is_parameter(s, i)
        {
            let is_set = s.is_punct(s.next_meaningful(i), b"=")
                || s.is_any_keyword(s.prev_meaningful(i), &[b"as"])
                || s.is_punct(s.prev_meaningful(i), b"=>");
            return !is_set;
        }
        i += 1;
    }
    false
}

/// Takes the comments around the variable too, and what follows up to the ")"
/// or an empty rest of the line.
fn remove_variable(s: &mut Stream, variable: usize, close: usize) {
    let start = s.prev_meaningful(variable).map_or(variable, |p| p + 1);
    for i in start..=variable {
        s.clear(i);
    }
    let mut ends_line_comment = false;
    for i in variable + 1..close {
        let t = s.at(i);
        let is_line_comment = t.is_line_comment();
        if t.kind == Kind::Whitespace {
            let v = t.value.to_vec();
            let mut pos = 0;
            if ends_line_comment {
                pos = v.iter().position(|&c| c == b'\n').map_or(0, |p| p + 1);
            }
            for line in v[pos..].split_inclusive(|&c| c == b'\n') {
                if matches!(line, b"\n" | b"\r\n") {
                    s.set_value(i, &v[pos..]);
                    return;
                }
                pos += line.len();
            }
        }
        ends_line_comment = is_line_comment;
        s.clear(i);
    }
}
