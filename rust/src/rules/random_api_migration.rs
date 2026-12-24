use crate::calls::{arguments, find_call, ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Calls mt_rand() and its family instead of rand(), or the configured
/// replacements.
#[derive(Clone)]
pub struct RandomApiMigration {
    /// Sorted by the replaced function.
    pub replacements: Vec<(String, String)>,
}

impl Default for RandomApiMigration {
    fn default() -> Self {
        let replacements = [
            ("getrandmax", "mt_getrandmax"),
            ("rand", "mt_rand"),
            ("srand", "mt_srand"),
        ];
        RandomApiMigration {
            replacements: replacements
                .iter()
                .map(|(from, to)| (from.to_string(), to.to_string()))
                .collect(),
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(Value::Object(replacements)) = options.get("replacements") {
            f.replacements = replacements
                .iter()
                .filter_map(|(from, to)| Some((from.clone(), to.as_str()?.to_string())))
                .collect();
            f.replacements.sort();
            f.replacements.dedup_by(|a, b| a.0 == b.0);
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (function, replacement) in &self.replacements {
            if function == replacement {
                continue;
            }
            let counts = FUNCTIONS.iter().find(|(name, _)| name == function);
            let mut from = 0;
            while let Some(call) = find_call(s, function.as_bytes(), from, s.len()) {
                let count = call.close.map(|close| arguments(s, call.open, close).len());
                let is_allowed =
                    |count: &usize| counts.is_some_and(|(_, counts)| counts.contains(count));
                let Some(count) = count.filter(is_allowed) else {
                    break;
                };
                s.set_value(call.name, replacement.as_bytes());
                from = call.open;
                if count == 0 && replacement == "random_int" {
                    let inserted = [
                        Token::new(Kind::Number, b"0"),
                        punct(b","),
                        space(),
                        ident(b"getrandmax"),
                        punct(b"("),
                        punct(b")"),
                    ];
                    for t in inserted.into_iter().rev() {
                        s.insert_at(call.open + 1, t);
                    }
                }
                changed = true;
            }
        }
        changed
    }
}

/// Functions with the argument counts they take.
const FUNCTIONS: &[(&str, &[usize])] = &[
    ("mt_getrandmax", &[0]),
    ("getrandmax", &[0]),
    ("mt_rand", &[1, 2]),
    ("rand", &[0, 2]),
    ("srand", &[0, 1]),
    ("mt_srand", &[0, 1]),
    ("random_int", &[0, 2]),
];
