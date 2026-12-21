use super::return_assignment::{has_weak_operator, is_used_after_try};
use crate::calls::{block_end, is_name, punct, relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Returns a value instead of a variable that only holds it: "$a = 1; return $a;" -> "return 1;".
pub struct UselessVariable;

impl Fixer for UselessVariable {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Variables\UselessVariableSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Variables/UselessVariableSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while let Some(found) = find(s) {
            replace(s, &found);
            relex(s);
            changed = true;
        }
        changed
    }
}

/// "$a = 1; return $a;"
struct Found {
    assigned: usize,
    operator: usize,
    semicolon: usize,
    end: usize,
}

fn find(s: &Stream) -> Option<Found> {
    let returns: Vec<usize> = code_tokens(s)
        .into_iter()
        .filter(|&i| s.is_keyword(Some(i), b"return"))
        .collect();
    if returns.is_empty() {
        return None;
    }
    let scopes = scopes(s);
    returns
        .into_iter()
        .find_map(|i| useless_variable(s, &scopes, i))
}

/// For each token the "{" of the innermost function it is in.
fn scopes(s: &Stream) -> Vec<Option<usize>> {
    let mut open: Vec<(usize, Option<usize>)> = Vec::new();
    let mut scopes = Vec::with_capacity(s.len());
    for i in 0..s.len() {
        while open.last().is_some_and(|&(end, _)| end <= i) {
            open.pop();
        }
        let scope = open.last().and_then(|&(_, scope)| scope);
        scopes.push(scope);
        if s.is_punct(Some(i), b"{")
            && s.brace_owner(i)
                .is_some_and(|owner| s.is_keyword(Some(owner), b"function"))
        {
            open.push((s.match_forward(i).unwrap_or(s.len()), Some(i)));
        }
    }
    scopes
}

fn useless_variable(s: &Stream, scopes: &[Option<usize>], i: usize) -> Option<Found> {
    let variable = s
        .next_meaningful(i)
        .filter(|&v| s.kind(v) == Kind::Variable)?;
    let end = s
        .next_meaningful(variable)
        .filter(|&n| s.is_punct(Some(n), b";"))?;
    let name = &s.at(variable).value;
    let assigned = previous_mention(s, scopes, i, name)?;
    let operator = assignment(s, assigned)?;
    let semicolon = semicolon(s, scopes, assigned)?;
    let before = s.prev_meaningful(assigned)?;
    let starts_statement =
        s.is_any_punct(Some(before), &[b";", b"{", b"}"]) || s.kind(before) == Kind::OpenTag;
    let is_by_reference = s.is_punct(s.next_meaningful(operator), b"&");
    if s.next_meaningful(semicolon) != Some(i)
        || !starts_statement
        || is_by_reference
        || is_in_head_or_call(s, assigned)
        || has_var_annotation(s, assigned)
        || has_weak_operator(s, operator, semicolon)
        || is_assigned_before(s, scopes, assigned, name)
    {
        return None;
    }
    let function = scopes[i].and_then(|open| Some((s.brace_owner(open)?, open)));
    let (from, to) = match function {
        Some((keyword, open)) => (keyword, s.match_forward(open)?),
        None => (0, s.len() - 1),
    };
    let returns_reference =
        function.is_some_and(|(keyword, _)| s.is_punct(s.next_meaningful(keyword), b"&"));
    let is_parameter = function.is_some_and(|(keyword, open)| {
        (keyword..open).any(|j| s.kind(j) == Kind::Variable && s.at(j).value == *name)
    });
    let outlives = is_parameter
        || name.starts_with(b"$_")
        || name == b"$GLOBALS"
        || (from..to).any(|j| s.at(j).is(Kind::Variable, name) && is_shared(s, j));
    (!returns_reference && !outlives && !is_used_after_try(s, variable, from, to)).then_some(
        Found {
            assigned,
            operator,
            semicolon,
            end,
        },
    )
}

/// The variable at i is a reference, static or global, so that others can read it.
fn is_shared(s: &Stream, i: usize) -> bool {
    let assigned_reference = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"="))
        .is_some_and(|equals| s.is_punct(s.next_meaningful(equals), b"&"));
    let prev = s.prev_meaningful(i);
    let is_reference = prev
        .filter(|_| s.is_punct(prev, b"&"))
        .and_then(|reference| s.prev_meaningful(reference))
        .is_some_and(|p| !ends_value(s, p));
    let is_declared = || {
        let start = (0..i).rev().find(|&j| {
            s.is_any_punct(Some(j), &[b";", b"{", b"}", b"(", b")", b"::"])
                || s.is_any_keyword(Some(j), &[b"global", b"static"])
        });
        s.is_any_keyword(start, &[b"global", b"static"])
    };
    assigned_reference || is_reference || is_declared()
}

fn ends_value(s: &Stream, i: usize) -> bool {
    matches!(
        s.kind(i),
        Kind::Variable | Kind::Ident | Kind::Number | Kind::String
    ) || s.is_any_punct(Some(i), &[b")", b"]", b"}"])
}

/// The last mention of the variable before i, in the same function.
fn previous_mention(s: &Stream, scopes: &[Option<usize>], i: usize, name: &[u8]) -> Option<usize> {
    for j in (0..i).rev() {
        if scopes[j] != scopes[i] {
            // the function i is in starts here
            if scopes[i].is_some_and(|open| j <= open) {
                return None;
            }
            continue;
        }
        let is_mention =
            s.at(j).is(Kind::Variable, name) && !s.is_punct(s.prev_meaningful(j), b"::");
        if is_mention {
            return Some(j);
        }
        // PHP_CodeSniffer looks no further than an arrow function
        if s.is_keyword(Some(j), b"fn") {
            return None;
        }
    }
    None
}

/// The operator after the variable at i, when it assigns.
fn assignment(s: &Stream, i: usize) -> Option<usize> {
    const ASSIGNMENTS: &[&[u8]] = &[
        b"=", b"+=", b"-=", b"*=", b"/=", b"**=", b"%=", b"&=", b"|=", b"^=", b"<<=", b">>=", b".=",
    ];
    s.next_meaningful(i)
        .filter(|&n| s.is_any_punct(Some(n), ASSIGNMENTS))
}

fn semicolon(s: &Stream, scopes: &[Option<usize>], i: usize) -> Option<usize> {
    (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b";") && scopes[j] == scopes[i])
}

/// The last head of a control structure before i, or the last call, has i in
/// its parentheses: also when i is in a closure there.
fn is_in_head_or_call(s: &Stream, i: usize) -> bool {
    const HEADS: &[&[u8]] = &[b"while", b"for", b"foreach", b"switch", b"if", b"elseif"];
    let has_in_parentheses = |before: Option<usize>| {
        before
            .and_then(|b| s.next_meaningful(b))
            .filter(|&open| s.is_punct(Some(open), b"(") && open < i)
            .and_then(|open| s.match_forward(open))
            .is_some_and(|close| i < close)
    };
    let head = (0..i).rev().find(|&j| s.is_any_keyword(Some(j), HEADS));
    let name = (0..i).rev().find(|&j| is_plain_name(s, j));
    has_in_parentheses(head) || has_in_parentheses(name)
}

fn is_plain_name(s: &Stream, i: usize) -> bool {
    const OWN_TOKENS: &[&[u8]] = &[
        b"true",
        b"false",
        b"null",
        b"exit",
        b"die",
        b"eval",
        b"self",
        b"parent",
        b"__halt_compiler",
    ];
    let is_separator = |j: Option<usize>| j.is_some_and(|j| j < s.len()) && s.is_punct(j, b"\\");
    is_name(s, i)
        && !is_separator(i.checked_sub(1))
        && !is_separator(Some(i + 1))
        && (s.is_member_name(i)
            || !OWN_TOKENS
                .iter()
                .any(|name| s.at(i).value.eq_ignore_ascii_case(name)))
}

/// A doc comment before the variable gives its type: "@var int $a".
fn has_var_annotation(s: &Stream, i: usize) -> bool {
    let Some(doc) = s
        .prev_non_whitespace(i)
        .filter(|&p| s.kind(p) == Kind::DocComment)
    else {
        return false;
    };
    s.at(doc).value.split(|&c| c == b'\n').any(|line| {
        let mut words = line
            .split(|c| c.is_ascii_whitespace())
            .filter(|w| !w.is_empty())
            .skip_while(|w| {
                ![&b"@var"[..], b"@phpstan-var", b"@psalm-var"]
                    .iter()
                    .any(|tag| w.ends_with(tag))
            })
            .skip(2);
        words.any(|w| w == s.at(i).value)
    })
}

/// "$a = 1; $a = 2; return $a;", also with the first one in a block
fn is_assigned_before(s: &Stream, scopes: &[Option<usize>], i: usize, name: &[u8]) -> bool {
    let Some(first) =
        previous_mention(s, scopes, i, name).filter(|&first| assignment(s, first).is_some())
    else {
        return false;
    };
    if semicolon(s, scopes, first).and_then(|end| s.next_meaningful(end)) == Some(i) {
        return true;
    }
    let block = (0..first).rev().find(|&j| {
        s.is_punct(Some(j), b"{") && s.match_forward(j).is_some_and(|close| close > first)
    });
    let owner = block.and_then(|open| s.brace_owner(open));
    let Some(owner) = owner.filter(|&o| !s.is_keyword(Some(o), b"switch")) else {
        return false;
    };
    let mut end = block.and_then(|open| s.match_forward(open));
    if s.is_keyword(Some(owner), b"do") {
        end = end.and_then(|end| s.next_punct(end, &[b";"]));
    }
    end.and_then(|end| s.next_meaningful(end)) == Some(i)
}

fn replace(s: &mut Stream, found: &Found) {
    let Found {
        assigned,
        operator,
        semicolon,
        end,
    } = *found;
    for i in semicolon + 1..=end {
        s.clear(i);
    }
    let value = s.next_meaningful(operator).unwrap_or(semicolon);
    let is_split = value > operator + 1;
    if s.is_punct(Some(operator), b"=") {
        if !is_split {
            s.insert_at(operator + 1, space());
        }
        for i in assigned + 1..=operator {
            s.clear(i);
        }
        s.set_value(assigned, b"return");
        return;
    }
    let mut sign = s.at(operator).value.to_vec();
    sign.pop();
    if needs_parentheses(s, &sign, value, semicolon) {
        s.insert_at(semicolon, punct(b")"));
        s.insert_at(value, punct(b"("));
    } else if !is_split
        && (s.kind(value) == Kind::Number || s.is_any_punct(Some(value), &[b"-", b"+", b"&"]))
    {
        // "$a -= -1" without a space would give "$a --1"
        s.insert_at(operator + 1, space());
    }
    s.set_value(operator, sign);
    s.insert_at(assigned, space());
    s.insert_at(assigned, Token::new(Kind::Keyword, b"return"));
}

/// "$a *= 1 + 2" is "$a * (1 + 2)".
fn needs_parentheses(s: &Stream, sign: &[u8], from: usize, to: usize) -> bool {
    let level = precedence(sign);
    let mut i = from;
    let mut prev = None;
    while i < to {
        let t = s.at(i);
        let is_binary = prev.is_some_and(|p| ends_value(s, p));
        let is_weak = if t.kind == Kind::Punct && (is_binary || t.value == b"?") {
            let other = precedence(&t.value);
            let is_chain = sign == t.value && sign != b"-" && sign != b"/" && sign != b"%";
            other < level || (other == level && !is_chain && sign != b"+")
        } else {
            t.kind == Kind::Keyword
                && (t.value.to_ascii_lowercase().starts_with(b"yield")
                    || s.is_any_keyword(
                        Some(i),
                        &[
                            b"include",
                            b"include_once",
                            b"require",
                            b"require_once",
                            b"print",
                            b"throw",
                            b"fn",
                        ],
                    ))
        };
        if is_weak {
            return true;
        }
        let end = block_end(s, i).unwrap_or(i);
        if !s.at(end).is_trivia() {
            prev = Some(end);
        }
        i = end + 1;
    }
    false
}

/// How tight a binary operator binds. Other tokens are part of an operand.
fn precedence(v: &[u8]) -> u8 {
    match v {
        b"*" | b"/" | b"%" => 11,
        b"+" | b"-" => 10,
        b"<<" | b">>" => 9,
        b"." => 8,
        b"<" | b">" | b"<=" | b">=" => 7,
        b"==" | b"!=" | b"===" | b"!==" | b"<>" | b"<=>" => 6,
        b"&" => 5,
        b"^" => 4,
        b"|" => 3,
        b"&&" => 2,
        b"||" => 1,
        b"??" | b"?" | b"=" => 0,
        v if v.ends_with(b"=") => 0,
        _ => 12,
    }
}
