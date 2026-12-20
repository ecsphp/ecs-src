use crate::calls::{arguments, find_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Calls mt_rand() and its family instead of rand().
pub struct RandomApiMigration;

impl Fixer for RandomApiMigration {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/RandomApiMigrationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (function, counts) in FUNCTIONS {
            let mut from = 0;
            while let Some(call) = find_call(s, function, from, s.len()) {
                let count = call.close.map(|close| arguments(s, call.open, close).len());
                if !count.is_some_and(|count| counts.contains(&count)) {
                    break;
                }
                s.set_value(call.name, [b"mt_", *function].concat());
                from = call.open;
                changed = true;
            }
        }
        changed
    }
}

/// Functions with the argument counts they take.
const FUNCTIONS: &[(&[u8], &[usize])] = &[
    (b"getrandmax", &[0]),
    (b"rand", &[0, 2]),
    (b"srand", &[0, 1]),
];
