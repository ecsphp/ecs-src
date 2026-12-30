use crate::class_like::body_open;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes variables a closure imports with "use" but does not use.
pub struct LambdaNotUsedImport;

impl Fixer for LambdaNotUsedImport {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\LambdaNotUsedImportFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/LambdaNotUsedImportFixer.php")
    }

    fn priority(&self) -> i32 {
        31
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let Some((import, close)) = import_list(s, i) else {
                continue;
            };
            let Some(body) = s.next_punct(close, &[b"{"]) else {
                continue;
            };
            let variables: Vec<usize> = (import..close)
                .filter(|&v| s.kind(v) == Kind::Variable)
                .collect();
            let Some(used) = used_variables(s, body) else {
                continue;
            };
            let unused: Vec<usize> = variables
                .iter()
                .copied()
                .filter(|&v| {
                    let name = &s.at(v).value;
                    !s.is_punct(s.prev_meaningful(v), b"&")
                        && !SPECIAL.contains(&name.as_slice())
                        && !used.iter().any(|u| *u == *name)
                })
                .collect();
            if unused.is_empty() {
                continue;
            }
            if unused.len() == variables.len() {
                remove_list(s, import, close);
            } else {
                for &v in unused.iter().rev() {
                    remove_import(s, v);
                }
            }
            changed = true;
        }
        s.clear_empty_tokens();
        changed
    }
}

const SPECIAL: &[&[u8]] = &[
    b"$this",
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

/// The "use" and the ")" after it of the closure whose "function" is at i.
fn import_list(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !s.is_keyword(Some(i), b"function") {
        return None;
    }
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    let import = s.next_meaningful(s.match_forward(open)?)?;
    if !s.is_keyword(Some(import), b"use") {
        return None;
    }
    Some((import, s.match_forward(s.next_meaningful(import)?)?))
}

/// The names of the variables in the closure body opened at open. None when
/// code in it can use variables without naming them.
fn used_variables(s: &Stream, open: usize) -> Option<Vec<Vec<u8>>> {
    let close = s.match_forward(open)?;
    let mut names = Vec::new();
    let mut i = open;
    while i < close {
        let t = s.at(i);
        match t.kind {
            // "$$name"
            Kind::Variable if t.value == b"$" => return None,
            Kind::Variable => names.push(t.value.to_vec()),
            Kind::Ident
                if [&b"compact"[..], b"eval"]
                    .iter()
                    .any(|name| t.value.eq_ignore_ascii_case(name))
                    && s.is_punct(s.next_meaningful(i), b"(")
                    && !s.is_member_name(i) =>
            {
                return None;
            }
            Kind::String => names.extend(braced_names(t)?),
            Kind::Keyword => {
                let uses_scope = s.is_any_keyword(
                    Some(i),
                    &[
                        b"eval",
                        b"include",
                        b"include_once",
                        b"require",
                        b"require_once",
                    ],
                );
                if uses_scope {
                    return None;
                }
                // of functions and classes only the head is in this scope
                let nested = if s.is_class_like(i) {
                    body_open(s, i)
                } else if s.is_keyword(Some(i), b"function") {
                    s.next_punct(i, &[b"{"])
                } else {
                    None
                };
                if let Some(nested) = nested {
                    let head = s.tokens()[i..nested].iter();
                    names.extend(
                        head.filter(|t| t.kind == Kind::Variable)
                            .map(|t| t.value.to_vec()),
                    );
                    i = s.match_forward(nested)?;
                }
            }
            _ => {}
        }
        i += 1;
    }
    Some(names)
}

/// The names in "${name}"; the lexer leaves them in the string.
fn braced_names(t: &Token) -> Option<Vec<Vec<u8>>> {
    let mut names = Vec::new();
    if t.is_literal() && t.value.starts_with(b"'") {
        return Some(names);
    }
    for at in 0..t.value.len() {
        let Some(rest) = t.value[at..].strip_prefix(b"${") else {
            continue;
        };
        let is_word = |c: &&u8| **c == b'_' || **c >= 0x80 || c.is_ascii_alphanumeric();
        let len = rest.iter().take_while(is_word).count();
        if len == 0 {
            return None;
        }
        names.push([b"$", &rest[..len]].concat());
    }
    Some(names)
}

/// Clears the whole "use (...)", except its comments.
fn remove_list(s: &mut Stream, import: usize, close: usize) {
    for i in (import..=close).rev() {
        let follows_comment = s.kind(i) == Kind::Whitespace
            && s.prev_non_whitespace(i)
                .is_some_and(|p| s.at(p).is_comment());
        if !s.at(i).is_comment() && !follows_comment {
            s.clear_and_merge_space(i);
        }
    }
}

/// Clears the variable and a comma next to it.
fn remove_import(s: &mut Stream, i: usize) {
    s.clear_and_merge_space(i);
    let before = s.prev_meaningful(i);
    let comma = if s.is_punct(before, b",") {
        before
    } else {
        s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b","))
    };
    if let Some(comma) = comma {
        s.clear_and_merge_space(comma);
    }
}
