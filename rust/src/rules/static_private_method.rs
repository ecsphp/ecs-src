use crate::calls::{ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes private methods that do not use $this static.
pub struct StaticPrivateMethod;

impl Fixer for StaticPrivateMethod {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\StaticPrivateMethodFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/StaticPrivateMethodFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // a static method can make the methods that call it static too
        loop {
            let mut fixed = false;
            for i in (1..s.len()).rev() {
                if !s.is_keyword(Some(i), b"class") {
                    continue;
                }
                if let Some(open) = s
                    .next_punct(i, &[b"{"])
                    .filter(|&open| s.match_forward(open).is_some())
                {
                    fixed |= fix_class(s, open);
                }
            }
            if !fixed {
                return changed;
            }
            changed = true;
        }
    }
}

struct Method {
    keyword: usize,
    open: usize,
    close: usize,
}

fn fix_class(s: &mut Stream, open: usize) -> bool {
    let mut names = Vec::new();
    for method in methods(s, open) {
        let Some(name) = s
            .next_meaningful(method.keyword)
            .filter(|&name| can_be_static(s, &method, &s.at(name).value))
        else {
            continue;
        };
        names.push(s.at(name).value.to_vec());
        s.insert_slice_at(
            method.keyword,
            vec![Token::new(Kind::Keyword, b"static"), space()],
        );
    }
    if names.is_empty() {
        return false;
    }
    for method in methods(s, open) {
        call_statically(s, method.open, method.close, &names);
    }
    true
}

/// The methods with a body, last one first.
fn methods(s: &Stream, open: usize) -> Vec<Method> {
    let mut methods = Vec::new();
    let mut i = s.match_forward(open).unwrap_or(open);
    while i > open + 2 {
        i -= 1;
        if s.is_punct(Some(i), b"}") {
            i = s
                .match_backward(i)
                .filter(|&start| start > open)
                .unwrap_or(i);
        } else if s.is_keyword(Some(i), b"function")
            && !is_abstract(s, i)
            && let Some(start) = s.next_punct(i, &[b"{"])
            && let Some(close) = s.match_forward(start)
        {
            methods.push(Method {
                keyword: i,
                open: start,
                close,
            });
        }
    }
    methods
}

fn is_abstract(s: &Stream, keyword: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[b"public", b"protected", b"private", b"final", b"static"];
    let mut before = s.prev_meaningful(keyword);
    while let Some(i) = before.filter(|_| s.is_any_keyword(before, MODIFIERS)) {
        before = s.prev_meaningful(i);
    }
    s.is_keyword(before, b"abstract")
}

fn can_be_static(s: &Stream, method: &Method, name: &[u8]) -> bool {
    const MAGIC: &[&[u8]] = &[b"__clone", b"__construct", b"__destruct", b"__wakeup"];
    let name = name.to_ascii_lowercase();
    let mut visibility = s.prev_meaningful(method.keyword);
    if let Some(i) = visibility.filter(|_| s.is_keyword(visibility, b"final")) {
        visibility = s.prev_meaningful(i);
    }
    let is_private = s.is_keyword(visibility, b"private");
    let is_static = visibility.is_some_and(|i| s.is_keyword(s.prev_meaningful(i), b"static"));
    if MAGIC.contains(&&name[..]) || !is_private || is_static {
        return false;
    }
    let mut i = method.open + 1;
    while i + 1 < method.close {
        if let Some(end) = anonymous_class_end(s, i) {
            i = end;
        } else if s.is_keyword(Some(i), b"function")
            || s.at(i).is(Kind::Ident, b"debug_backtrace")
            || (s.at(i).is(Kind::Variable, b"$this")
                && called_method(s, i).is_none_or(|(_, called)| s.at(called).value != name))
        {
            return false;
        }
        i += 1;
    }
    true
}

/// The "->" and the name in "$this->name(".
fn called_method(s: &Stream, this: usize) -> Option<(usize, usize)> {
    let operator = s
        .next_meaningful(this)
        .filter(|&i| s.is_punct(Some(i), b"->"))?;
    let name = s.next_meaningful(operator)?;
    s.is_punct(s.next_meaningful(name), b"(")
        .then_some((operator, name))
}

fn anonymous_class_end(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_anonymous_class(i) {
        return None;
    }
    s.match_forward(s.next_punct(i, &[b"{"])?)
}

fn call_statically(s: &mut Stream, open: usize, close: usize, names: &[Vec<u8>]) {
    let mut i = open + 1;
    while i + 1 < close {
        if s.is_keyword(Some(i), b"function")
            && let Some(start) = s.next_punct(i, &[b"{"])
            && let Some(end) = s.match_forward(start)
        {
            if !s.is_keyword(s.prev_meaningful(i), b"static") {
                call_statically(s, start, end, names);
            }
            i = end;
        } else if let Some(end) = anonymous_class_end(s, i) {
            i = end;
        } else if s.at(i).is(Kind::Variable, b"$this")
            && let Some((operator, name)) = called_method(s, i)
            && names.iter().any(|n| *n == s.at(name).value)
        {
            s.set(i, ident(b"self"));
            s.set(operator, punct(b"::"));
        }
        i += 1;
    }
}
