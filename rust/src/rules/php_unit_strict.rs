use crate::calls::arguments;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{is_own_call, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses strict assertions: assertEquals() -> assertSame().
pub struct PhpUnitStrict;

impl Fixer for PhpUnitStrict {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitStrictFixer.php")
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
            for &(loose, strict) in NAMES {
                // like PHP-CS-Fixer, also looks at the next one after the class
                for i in open..s.len() {
                    if !s.at(i).is(Kind::Ident, loose) {
                        continue;
                    }
                    if is_own_call(s, i) && matches!(argument_count(s, i), Some(2 | 3)) {
                        s.set_value(i, strict);
                        changed = true;
                    }
                    if i >= close {
                        break;
                    }
                }
            }
        }
        changed
    }
}

const NAMES: &[(&[u8], &[u8])] = &[
    (b"assertAttributeEquals", b"assertAttributeSame"),
    (b"assertAttributeNotEquals", b"assertAttributeNotSame"),
    (b"assertEquals", b"assertSame"),
    (b"assertNotEquals", b"assertNotSame"),
];

fn argument_count(s: &Stream, name: usize) -> Option<usize> {
    let open = s.next_meaningful(name)?;
    Some(arguments(s, open, s.match_forward(open)?).len())
}
