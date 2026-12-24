use crate::calls::arguments;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{is_own_call, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses strict assertions: assertEquals() -> assertSame(). The assertions
/// option lists the loose ones to replace, all four by default.
#[derive(Clone, Default)]
pub struct PhpUnitStrict {
    pub assertions: Option<Vec<String>>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(list) = options.get("assertions").and_then(Value::as_strings) {
            f.assertions = Some(list.into_iter().map(str::to_owned).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let names: Vec<(&[u8], &[u8])> = match &self.assertions {
            None => NAMES.to_vec(),
            Some(list) => list
                .iter()
                .filter_map(|a| NAMES.iter().find(|n| n.0 == a.as_bytes()).copied())
                .collect(),
        };
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for &(loose, strict) in &names {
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
