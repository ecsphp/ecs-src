use crate::class_elements::{Element, ElementKind, elements, reorder};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{ProviderName, provider_names, test_classes};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts each data provider after the test that uses it, or with the placement
/// "before" in front of it.
#[derive(Clone, Copy, Default)]
pub struct PhpUnitDataProviderMethodOrder {
    pub before: bool,
}

impl Fixer for PhpUnitDataProviderMethodOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderMethodOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDataProviderMethodOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        64
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(placement) = options.get("placement").and_then(Value::as_str) {
            f.before = placement == "before";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            if let Some(open) = s.next_punct(class, &[b"{"]) {
                let elements = elements(s, open);
                let sorted = with_providers_after_tests(s, open, &elements, self.before);
                changed |= reorder(s, open, &elements, &sorted);
            }
        }
        changed
    }
}

/// A place that names a data provider.
struct Usage {
    /// The name of the test method
    test: usize,
    offset: usize,
    /// The name of the provider method
    provider: usize,
}

fn with_providers_after_tests(
    s: &Stream,
    open: usize,
    elements: &[Element],
    before: bool,
) -> Vec<Element> {
    let mut sorted = elements.to_vec();
    let Some(last) = elements.last() else {
        return sorted;
    };
    let usages = usages(s, open, last.end);
    let mut placed: Vec<&[u8]> = Vec::new();
    let mut previous: Option<(&[u8], &[u8])> = None;
    for usage in &usages {
        let test = s.at(usage.test).value.as_slice();
        let provider = s.at(usage.provider).value.as_slice();
        if placed.contains(&provider) {
            continue;
        }
        if before {
            placed.push(provider);
            move_before(&mut sorted, test, provider);
            continue;
        }
        // a second provider of the test goes after the first one
        let anchor = match previous {
            Some((previous_test, previous_provider)) if previous_test == test => previous_provider,
            _ => test,
        };
        if !move_after(&mut sorted, anchor, provider) {
            placed.push(provider);
        }
        previous = Some((test, provider));
    }
    sorted
}

/// Moves the method called name behind the method called anchor.
fn move_after(elements: &mut Vec<Element>, anchor: &[u8], name: &[u8]) -> bool {
    let find = |name: &[u8]| {
        elements
            .iter()
            .rposition(|e| e.kind == ElementKind::Method && e.name == name)
    };
    let (Some(to), Some(from)) = (find(anchor), find(name)) else {
        return false;
    };
    if from == to + 1 || from == to {
        return false;
    }
    let element = elements.remove(from);
    elements.insert(if from < to { to } else { to + 1 }, element);
    true
}

/// Moves the method called name in front of the method called anchor.
fn move_before(elements: &mut Vec<Element>, anchor: &[u8], name: &[u8]) {
    let find = |name: &[u8]| {
        elements
            .iter()
            .rposition(|e| e.kind == ElementKind::Method && e.name == name)
    };
    let (Some(to), Some(from)) = (find(anchor), find(name)) else {
        return;
    };
    if from + 1 == to || from == to {
        return;
    }
    let element = elements.remove(from);
    elements.insert(if from < to { to - 1 } else { to }, element);
}

/// The usages in the class body open..end, in the order of the tests.
fn usages(s: &Stream, open: usize, end: usize) -> Vec<Usage> {
    let methods: Vec<usize> = (open..end)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| s.next_non_whitespace(i))
        .filter(|&name| s.kind(name) == Kind::Ident)
        .collect();
    let mut out: Vec<Usage> = Vec::new();
    for &test in &methods {
        for ProviderName { offset, name, .. } in provider_names(s, test) {
            let provider = methods
                .iter()
                .rfind(|&&m| s.at(m).value.eq_ignore_ascii_case(&name));
            if let Some(&provider) = provider {
                out.retain(|u| u.test != test || u.provider != provider);
                out.push(Usage {
                    test,
                    offset,
                    provider,
                });
            }
        }
    }
    // PHP-CS-Fixer looks at the providers one by one
    out.sort_by_key(|u| (u.test, u.offset, u.provider));
    out
}
