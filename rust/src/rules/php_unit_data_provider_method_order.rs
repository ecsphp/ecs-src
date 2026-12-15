use crate::class_elements::{Element, ElementKind, elements, reorder};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::test_classes;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts each data provider after the test that uses it.
pub struct PhpUnitDataProviderMethodOrder;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in test_classes(s).into_iter().rev() {
            if let Some(open) = s.next_punct(class, &[b"{"]) {
                let elements = elements(s, open);
                let sorted = with_providers_after_tests(s, open, &elements);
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

fn with_providers_after_tests(s: &Stream, open: usize, elements: &[Element]) -> Vec<Element> {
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

/// The usages in the class body open..end, in the order of the tests.
fn usages(s: &Stream, open: usize, end: usize) -> Vec<Usage> {
    let methods: Vec<usize> = (open..end)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| s.next_non_whitespace(i))
        .filter(|&name| s.kind(name) == Kind::Ident)
        .collect();
    let mut out: Vec<Usage> = Vec::new();
    for &test in &methods {
        for (offset, name) in provider_names(s, test) {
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

/// The providers that attributes and the doc comment of the method name, with
/// the offset in that comment.
fn provider_names(s: &Stream, method: usize) -> Vec<(usize, Vec<u8>)> {
    let mut out = Vec::new();
    let mut doc = None;
    for i in (0..method).rev() {
        if s.is_any_punct(Some(i), &[b";", b"{", b"}"]) || s.kind(i) == Kind::OpenTag {
            break;
        }
        if s.kind(i) == Kind::DocComment {
            doc = Some(i);
        } else if s.at(i).is(Kind::Ident, b"DataProvider")
            && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
            && let Some(name) = s.next_meaningful(open).filter(|&n| s.at(n).is_literal())
            && s.is_punct(s.next_meaningful(name), b")")
        {
            let v = &s.at(name).value;
            out.push((0, v[1..v.len().max(2) - 1].to_vec()));
        }
    }
    if let Some(doc) = doc {
        out.extend(provider_tags(&s.at(doc).value));
    }
    out
}

fn provider_tags(doc: &[u8]) -> Vec<(usize, Vec<u8>)> {
    const TAG: &[u8] = b"@dataProvider";
    let tags = (0..doc.len()).filter(|&at| doc[at..].starts_with(TAG));
    tags.filter_map(|at| {
        let rest = &doc[at + TAG.len()..];
        let space = rest
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t'))
            .count();
        let is_name = |c: &&u8| **c >= 0x80 || **c == b'_' || c.is_ascii_alphanumeric();
        let len = rest[space..].iter().take_while(is_name).count();
        let name = &rest[space..space + len];
        // "Other::provider" names no method of this class
        let is_local = !rest[space + len..].starts_with(b"::");
        (space > 0 && len > 0 && is_local).then(|| (at, name.to_vec()))
    })
    .collect()
}
