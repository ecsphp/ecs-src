use crate::calls::{relex, space};
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::statements::body_end;
use crate::stream::Stream;
use crate::token::Kind;

/// Includes files that code depends on with require, and those in a condition or
/// a value with include: "include('a.php');" -> "require 'a.php';".
pub struct IncludingFileSniff;

impl Fixer for IncludingFileSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Files\IncludingFileSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Files/IncludingFileSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const WORDS: &[&[u8]] = &[b"include", b"include_once", b"require", b"require_once"];
        let includes: Vec<usize> = (0..s.len())
            .filter(|&i| s.is_any_keyword(Some(i), WORDS))
            .collect();
        let mut changed = false;
        for i in includes.into_iter().rev() {
            let wanted = match (
                is_conditional(s, i),
                s.at(i).value.to_ascii_lowercase().as_slice(),
            ) {
                (true, b"require") => Some("include"),
                (true, b"require_once") => Some("include_once"),
                (false, b"include") => Some("require"),
                (false, b"include_once") => Some("require_once"),
                _ => None,
            };
            let open = s
                .next_meaningful(i)
                .filter(|&n| s.is_punct(Some(n), b"(") && !s.is_cast_paren(n));
            if let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?)))
            {
                s.remove_at(close);
                s.remove_at(open);
                if s.kind(open - 1) != Kind::Whitespace {
                    s.insert_at(open, space());
                }
                changed = true;
            }
            if let Some(wanted) = wanted {
                s.set_value(i, wanted);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn is_conditional(s: &Stream, i: usize) -> bool {
    let before = s.prev_meaningful(i);
    if before.is_some_and(|p| is_assignment(s.at(p)) || s.is_punct(before, b"=>")) {
        return true;
    }
    const BLOCKS: &[&[u8]] = &[b"if", b"for", b"foreach", b"while", b"switch", b"declare"];
    let mut depth = 0;
    for j in (0..i).rev() {
        let at = Some(j);
        if s.is_any_punct(at, &[b")", b"]", b"}"]) {
            depth += 1;
        } else if s.is_any_punct(at, &[b"(", b"[", b"{"]) {
            let is_around = depth == 0;
            depth = (depth - 1).max(0);
            let has_owner = (s.is_punct(at, b"{") && has_scope(s, j))
                || (s.is_punct(at, b"(") && has_parentheses_owner(s, j));
            if is_around && has_owner {
                return true;
            }
        } else if s.is_any_keyword(at, BLOCKS)
            && !s.is_member_name(j)
            && body_end(s, j).is_some_and(|end| end > i)
        {
            return true;
        }
    }
    false
}

fn has_scope(s: &Stream, open: usize) -> bool {
    let is_namespace = || {
        let mut prev = s.prev_meaningful(open);
        while let Some(p) = prev.filter(|&p| s.kind(p) == Kind::Ident || s.is_punct(Some(p), b"\\"))
        {
            prev = s.prev_meaningful(p);
        }
        s.is_keyword(prev, b"namespace")
    };
    s.brace_owner(open).is_some() || is_namespace()
}

/// The parentheses belong to a keyword or a function declaration, not to a call.
fn has_parentheses_owner(s: &Stream, open: usize) -> bool {
    const OWNERS: &[&[u8]] = &[
        b"array",
        b"list",
        b"function",
        b"use",
        b"while",
        b"for",
        b"foreach",
        b"switch",
        b"if",
        b"elseif",
        b"catch",
        b"declare",
        b"match",
        b"isset",
        b"empty",
        b"unset",
        b"fn",
    ];
    let mut owner = s.prev_meaningful(open);
    if s.is_any_keyword(owner, OWNERS) {
        return true;
    }
    let is_name = |i: usize| {
        let v = &s.at(i).value;
        s.kind(i) == Kind::Ident
            && [&b"eval"[..], b"exit", b"die"]
                .iter()
                .any(|n| v.eq_ignore_ascii_case(n))
    };
    if owner.is_some_and(is_name) {
        return true;
    }
    if s.is_punct(owner, b"&") {
        owner = owner.and_then(|o| s.prev_meaningful(o));
    }
    let before = owner.and_then(|o| s.prev_meaningful(o));
    s.is_keyword(before, b"function")
        || (s.is_keyword(owner, b"class") && s.is_keyword(before, b"new"))
}
