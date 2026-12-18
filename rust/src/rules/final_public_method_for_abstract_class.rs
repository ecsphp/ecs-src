use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes the public methods of abstract classes final.
pub struct FinalPublicMethodForAbstractClass;

impl Fixer for FinalPublicMethodForAbstractClass {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\FinalPublicMethodForAbstractClassFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/FinalPublicMethodForAbstractClassFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"abstract") {
                continue;
            }
            let declared =
                (i + 1..s.len()).find(|&j| s.is_any_keyword(Some(j), &[b"class", b"function"]));
            let body = declared
                .filter(|_| s.is_keyword(declared, b"class"))
                .and_then(|class| s.next_punct(class, &[b"{"]))
                .and_then(|open| Some((open, s.match_forward(open)?)));
            if let Some((open, close)) = body {
                changed |= fix_class(s, open, close);
            }
        }
        changed
    }
}

fn fix_class(s: &mut Stream, open: usize, close: usize) -> bool {
    let mut changed = false;
    let mut i = close;
    while i > open + 1 {
        i -= 1;
        if s.is_punct(Some(i), b"}") {
            i = s
                .match_backward(i)
                .filter(|&start| start > open)
                .unwrap_or(i);
            continue;
        }
        if !s.is_keyword(Some(i), b"public") {
            continue;
        }
        let mut function = s.next_meaningful(i);
        if let Some(modifier) = function.filter(|_| s.is_keyword(function, b"static")) {
            function = s.next_meaningful(modifier);
        }
        let Some(name) = function
            .filter(|_| s.is_keyword(function, b"function"))
            .and_then(|function| s.next_meaningful(function))
        else {
            continue;
        };
        if is_magic(&s.at(name).value) {
            continue;
        }
        let mut before = s.prev_meaningful(i);
        if let Some(modifier) = before.filter(|_| s.is_keyword(before, b"static")) {
            i = modifier;
            before = s.prev_meaningful(i);
        }
        if let Some(modifier) =
            before.filter(|_| s.is_any_keyword(before, &[b"abstract", b"final"]))
        {
            i = modifier;
            continue;
        }
        s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"final"), space()]);
        changed = true;
    }
    changed
}

fn is_magic(name: &[u8]) -> bool {
    const MAGIC: &[&[u8]] = &[
        b"__construct",
        b"__destruct",
        b"__call",
        b"__callstatic",
        b"__get",
        b"__set",
        b"__isset",
        b"__unset",
        b"__sleep",
        b"__wakeup",
        b"__tostring",
        b"__invoke",
        b"__set_state",
        b"__clone",
        b"__debuginfo",
    ];
    MAGIC.iter().any(|magic| name.eq_ignore_ascii_case(magic))
}
