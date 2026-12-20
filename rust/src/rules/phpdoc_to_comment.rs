use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns docblocks that document nothing into normal comments.
pub struct PhpdocToComment;

impl Fixer for PhpdocToComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocToCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        25
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || is_file_header(s, i) || documents_code(s, i) {
                continue;
            }
            let v = &s.at(i).value;
            let marks = v.iter().take_while(|c| matches!(c, b'/' | b'*')).count();
            let v = [b"/*", &v[marks..]].concat();
            s.set(i, Token::new(Kind::Comment, v));
            changed = true;
        }
        changed
    }
}

/// The docblock is the first thing after "<?php" and an optional declare().
pub(super) fn is_file_header(s: &Stream, i: usize) -> bool {
    if s.next_meaningful(i).is_none() {
        return false;
    }
    let mut before = s.prev_non_whitespace(i);
    if let Some(semicolon) = before.filter(|_| s.is_punct(before, b";")) {
        before = s
            .prev_meaningful(semicolon)
            .and_then(|close| s.match_backward(close))
            .and_then(|open| s.prev_meaningful(open))
            .filter(|&declare| s.is_keyword(Some(declare), b"declare"))
            .and_then(|declare| s.prev_non_whitespace(declare));
    }
    before.is_some_and(|p| s.kind(p) == Kind::OpenTag)
}

/// The code after the docblock, without attributes and "(".
fn documented(s: &Stream, i: usize) -> Option<usize> {
    let mut next = s.next_meaningful(i)?;
    loop {
        if s.kind(next) == Kind::AttributeStart {
            next = s.attribute_end(next)?;
        } else if !s.is_punct(Some(next), b"(") {
            return Some(next);
        }
        next = s.next_meaningful(next)?;
    }
}

pub(super) fn documents_code(s: &Stream, i: usize) -> bool {
    let Some(next) = documented(s, i) else {
        return false;
    };
    let at = Some(next);
    let t = s.at(next);
    let names_variable = |from: usize, to: usize| {
        let doc = &s.at(i).value;
        s.tokens()[from..to].iter().any(|t| {
            t.kind == Kind::Variable && doc.windows(t.value.len()).any(|part| part == t.value)
        })
    };
    match t.kind {
        Kind::Ident => t.value.eq_ignore_ascii_case(b"get") || t.value.eq_ignore_ascii_case(b"set"),
        Kind::Variable => s.is_any_punct(s.next_meaningful(next), ASSIGNMENTS),
        Kind::Punct => {
            s.is_punct(at, b"[")
                && s.match_forward(next)
                    .is_some_and(|end| names_variable(next, end))
        }
        Kind::Keyword => {
            let is_loop_or_condition =
                s.is_any_keyword(at, &[b"for", b"foreach", b"if", b"switch", b"while"]);
            if is_loop_or_condition {
                let open = s
                    .next_meaningful(next)
                    .filter(|&n| s.is_punct(Some(n), b"("));
                return open
                    .and_then(|open| Some((open, s.match_forward(open)?)))
                    .is_some_and(|(open, close)| names_variable(open, close));
            }
            if s.is_any_keyword(at, &[b"list", b"print", b"echo"]) {
                return s
                    .next_punct(next, &[b")"])
                    .is_some_and(|end| names_variable(next, end));
            }
            if s.is_keyword(at, b"case") {
                let owner = (0..next)
                    .rev()
                    .find(|&j| s.is_any_keyword(Some(j), &[b"enum", b"switch"]));
                return s.is_keyword(owner, b"enum");
            }
            if s.is_keyword(at, b"static") {
                return !s.is_punct(s.next_meaningful(next), b"::");
            }
            s.is_class_like(next)
                || s.is_property_modifier(next)
                || s.is_any_keyword(at, DOCUMENTED)
        }
        _ => false,
    }
}

const ASSIGNMENTS: &[&[u8]] = &[
    b"=", b"+=", b"-=", b"*=", b"/=", b"%=", b"**=", b"&=", b"|=", b"^=", b"<<=", b">>=", b"??=",
    b".=",
];

const DOCUMENTED: &[&[u8]] = &[
    b"function",
    b"fn",
    b"abstract",
    b"final",
    b"const",
    b"namespace",
    b"use",
    b"require",
    b"require_once",
    b"include",
    b"include_once",
];
