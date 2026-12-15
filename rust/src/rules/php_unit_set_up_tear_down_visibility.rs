use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::test_bodies;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes setUp() and tearDown() protected.
pub struct PhpUnitSetUpTearDownVisibility;

impl Fixer for PhpUnitSetUpTearDownVisibility {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitSetUpTearDownVisibilityFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitSetUpTearDownVisibilityFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s).into_iter().rev() {
            for method in set_up_and_tear_down(s, open, close).into_iter().rev() {
                match visibility(s, method) {
                    Some(i) if s.is_keyword(Some(i), b"public") => s.set_value(i, b"protected"),
                    Some(_) => continue,
                    None => s.insert_slice_at(
                        method,
                        vec![Token::new(Kind::Keyword, b"protected"), space()],
                    ),
                }
                changed = true;
            }
        }
        changed
    }
}

fn set_up_and_tear_down(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut methods = Vec::new();
    let mut i = open + 1;
    while i < close && methods.len() < 2 {
        if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(i);
        } else if s.is_keyword(Some(i), b"function")
            && s.next_meaningful(i).is_some_and(|name| {
                let name = &s.at(name).value;
                name.eq_ignore_ascii_case(b"setUp") || name.eq_ignore_ascii_case(b"tearDown")
            })
        {
            methods.push(i);
        }
        i += 1;
    }
    methods
}

fn visibility(s: &Stream, method: usize) -> Option<usize> {
    let mut before = s.prev_non_whitespace(method);
    while let Some(i) = before {
        if s.is_any_keyword(before, &[b"public", b"protected", b"private"]) {
            return before;
        }
        let is_modifier =
            s.is_any_keyword(before, &[b"final", b"abstract", b"readonly", b"static"]);
        if !is_modifier && s.kind(i) != Kind::Comment {
            return None;
        }
        before = s.prev_non_whitespace(i);
    }
    None
}
