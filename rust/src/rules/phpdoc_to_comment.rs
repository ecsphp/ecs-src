use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns docblocks that document nothing into normal comments.
/// A docblock with one of the ignored tags (lower case) stays, and with
/// allow_before_return_statement one before a return.
#[derive(Clone, Default)]
pub struct PhpdocToComment {
    pub ignored_tags: Vec<Vec<u8>>,
    pub allow_before_return_statement: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(tags) = options.get("ignored_tags").and_then(Value::as_array) {
            f.ignored_tags = tags
                .iter()
                .filter_map(|tag| Some(tag.as_str()?.as_bytes().to_ascii_lowercase()))
                .collect();
        }
        let allow = options.get("allow_before_return_statement");
        if let Some(v) = allow.and_then(Value::as_bool) {
            f.allow_before_return_statement = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || is_file_header(s, i) {
                continue;
            }
            let before_return =
                self.allow_before_return_statement && s.is_keyword(documented(s, i), b"return");
            if before_return || documents_code(s, i) || self.has_ignored_tag(&s.at(i).value) {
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

impl PhpdocToComment {
    /// A tag is "@" and name characters up to the last word boundary.
    fn has_ignored_tag(&self, doc: &[u8]) -> bool {
        if self.ignored_tags.is_empty() {
            return false;
        }
        let is_word = |c: Option<&u8>| c.is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric());
        let in_name = |c: &u8| is_word(Some(c)) || matches!(c, b'\\' | b'-');
        doc.iter()
            .enumerate()
            .filter(|&(_, &c)| c == b'@')
            .any(|(at, _)| {
                let name = &doc[at + 1..];
                let run = name.iter().take_while(|c| in_name(c)).count();
                let end = (1..=run)
                    .rev()
                    .find(|&end| is_word(name.get(end - 1)) != is_word(name.get(end)));
                end.is_some_and(|end| {
                    let tag = name[..end].to_ascii_lowercase();
                    self.ignored_tags.contains(&tag)
                })
            })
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
            if s.is_keyword(at, b"use") {
                return is_trait_use(s, next);
            }
            s.is_class_like(next)
                || s.is_property_modifier(next)
                || s.is_any_keyword(at, DOCUMENTED)
        }
        _ => false,
    }
}

/// "use" of a trait: a class body is around it.
fn is_trait_use(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth == 0 {
                return s.brace_owner(j).is_some_and(|owner| s.is_class_like(owner));
            }
            depth -= 1;
        }
    }
    false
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
    b"require",
    b"require_once",
    b"include",
    b"include_once",
];
