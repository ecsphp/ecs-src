use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{Provider, providers, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Names data providers after their test: "testFoo" -> "provideFooCases".
#[derive(Clone)]
pub struct PhpUnitDataProviderName {
    pub prefix: String,
    pub suffix: String,
}

impl Default for PhpUnitDataProviderName {
    fn default() -> Self {
        PhpUnitDataProviderName {
            prefix: "provide".to_string(),
            suffix: "Cases".to_string(),
        }
    }
}

impl Fixer for PhpUnitDataProviderName {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDataProviderNameFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(prefix) = options.get("prefix").and_then(Value::as_str) {
            f.prefix = prefix.to_string();
        }
        if let Some(suffix) = options.get("suffix").and_then(Value::as_str) {
            f.suffix = suffix.to_string();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            changed |= self.rename_providers(s, open, close);
        }
        changed
    }
}

impl PhpUnitDataProviderName {
    fn rename_providers(&self, s: &mut Stream, open: usize, close: usize) -> bool {
        let providers = providers(s, open, close);
        let tests: Vec<Vec<usize>> = providers
            .iter()
            .map(|provider| {
                let mut tests: Vec<usize> = provider
                    .usages
                    .iter()
                    .filter_map(|&usage| {
                        (usage..close).find(|&i| s.is_keyword(Some(i), b"function"))
                    })
                    .collect();
                tests.dedup();
                tests
            })
            .collect();
        let mut changed = false;
        for (provider, own_tests) in providers.iter().zip(&tests) {
            // only a provider with one test, that has no other provider
            let &[test] = &own_tests[..] else {
                continue;
            };
            if tests.iter().filter(|tests| tests.contains(&test)).count() > 1 {
                continue;
            }
            let Some(new) = self
                .new_name(s, test)
                .filter(|new| !has_method(s, open, close, new))
            else {
                continue;
            };
            rename(s, provider, &new);
            changed = true;
        }
        changed
    }

    fn new_name(&self, s: &Stream, test: usize) -> Option<Vec<u8>> {
        let name = s
            .next_meaningful(test)
            .filter(|&name| s.kind(name) == Kind::Ident)?;
        let mut name = s.at(name).value.as_slice();
        if name.len() >= 4 && name[..4].eq_ignore_ascii_case(b"test") {
            let underscores = name[4..].iter().take_while(|&&c| c == b'_').count();
            name = &name[4 + underscores..];
        }
        let mut name = name.to_vec();
        if let Some(first) = name.first_mut() {
            if self.prefix.is_empty() {
                first.make_ascii_lowercase();
            } else if !self.prefix.ends_with('_') {
                first.make_ascii_uppercase();
            }
        }
        Some([self.prefix.as_bytes(), &name[..], self.suffix.as_bytes()].concat())
    }
}

fn has_method(s: &Stream, open: usize, close: usize, name: &[u8]) -> bool {
    (open..close)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| s.next_meaningful(i))
        .any(|i| s.at(i).is(Kind::Ident, name))
}

fn rename(s: &mut Stream, provider: &Provider, new: &[u8]) {
    let old = s.at(provider.name).value.to_vec();
    s.set_value(provider.name, new);
    for &usage in &provider.usages {
        let v = &s.at(usage).value;
        let renamed = if s.kind(usage) == Kind::DocComment {
            rename_tags(v, &old, new)
        } else {
            [&v[..1], new, &v[..1]].concat()
        };
        s.set_value(usage, renamed);
    }
}

fn rename_tags(doc: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
    const TAG: &[u8] = b"@dataProvider";
    let mut out = Vec::with_capacity(doc.len() + new.len());
    let mut rest = doc;
    while let Some(&c) = rest.first() {
        if let Some(after) = rest.strip_prefix(TAG) {
            let space = after.iter().take_while(|c| c.is_ascii_whitespace()).count();
            let (space, name) = after.split_at(space);
            out.extend_from_slice(TAG);
            out.extend_from_slice(space);
            rest = name;
            let is_word = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | 0x80..);
            if let Some(after) = name.strip_prefix(old)
                && !space.is_empty()
                && !after.first().is_some_and(is_word)
            {
                out.extend_from_slice(new);
                rest = after;
            }
            continue;
        }
        out.push(c);
        rest = &rest[1..];
    }
    out
}
