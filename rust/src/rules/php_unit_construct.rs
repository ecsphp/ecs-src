use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{is_own_call, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses an assertion per constant: "assertSame(true, $a)" -> "assertTrue($a)".
pub struct PhpUnitConstruct;

impl Fixer for PhpUnitConstruct {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitConstructFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitConstructFixer.php")
    }

    fn priority(&self) -> i32 {
        -8
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for (method, is_negated) in [
                (&b"assertEquals"[..], false),
                (b"assertNotEquals", true),
                (b"assertNotSame", true),
                (b"assertSame", false),
            ] {
                let calls: Vec<usize> = (open..close)
                    .filter(|&i| s.at(i).is(Kind::Ident, method))
                    .filter(|&i| s.is_punct(s.next_meaningful(i), b"("))
                    .collect();
                for i in calls {
                    // like PHP-CS-Fixer, a call of another class ends the search
                    if !is_own_call(s, i) {
                        break;
                    }
                    changed |= fix_assert(s, i, is_negated).is_some();
                }
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

fn fix_assert(s: &mut Stream, i: usize, is_negated: bool) -> Option<()> {
    let first = s.next_meaningful(s.next_meaningful(i)?)?;
    if s.kind(first) != Kind::Ident {
        return None;
    }
    let name: &[u8] = match (
        s.at(first).value.to_ascii_lowercase().as_slice(),
        is_negated,
    ) {
        (b"true", false) => b"assertTrue",
        (b"true", true) => b"assertNotTrue",
        (b"false", false) => b"assertFalse",
        (b"false", true) => b"assertNotFalse",
        (b"null", false) => b"assertNull",
        (b"null", true) => b"assertNotNull",
        _ => return None,
    };
    let comma = s
        .next_meaningful(first)
        .filter(|&comma| s.is_punct(Some(comma), b","))?;
    let end = s.next_non_whitespace(comma)?;
    s.set_value(i, name);
    for j in first..end {
        s.clear(j);
    }
    Some(())
}
