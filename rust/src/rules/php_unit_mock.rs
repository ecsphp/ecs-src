use crate::calls::arguments;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::test_bodies;
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces getMock() with createMock() and createPartialMock().
pub struct PhpUnitMock;

impl Fixer for PhpUnitMock {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitMockFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitMockFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for i in open..close {
                let Some(name) = s
                    .next_meaningful(i)
                    .filter(|_| s.is_any_punct(Some(i), &[b"->", b"?->"]))
                    .filter(|&name| s.kind(name) == Kind::Ident)
                else {
                    continue;
                };
                if let Some(new) = new_name(s, name) {
                    s.set_value(name, new);
                    changed = true;
                }
            }
        }
        changed
    }
}

fn new_name(s: &Stream, i: usize) -> Option<&'static [u8]> {
    let name = &s.at(i).value;
    if name.eq_ignore_ascii_case(b"getMockWithoutInvokingTheOriginalConstructor") {
        return Some(b"createMock");
    }
    if !name.eq_ignore_ascii_case(b"getMock") {
        return None;
    }
    let open = s
        .next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    match arguments(s, open, s.match_forward(open)?).len() {
        1 => Some(b"createMock"),
        2 => Some(b"createPartialMock"),
        _ => None,
    }
}
