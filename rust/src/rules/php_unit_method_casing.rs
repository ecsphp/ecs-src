use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{attribute_names, doc_comment_place, test_classes};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the names of test methods in camel case.
pub struct PhpUnitMethodCasing;

impl Fixer for PhpUnitMethodCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitMethodCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in test_classes(s) {
            let body = s
                .next_punct(class, &[b"{"])
                .and_then(|open| Some((open, s.match_forward(open)?)));
            if let Some((open, close)) = body {
                changed |= rename_tests(s, open, close);
            }
        }
        changed
    }
}

fn rename_tests(s: &mut Stream, open: usize, close: usize) -> bool {
    let methods: Vec<(usize, usize)> = (open..close)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| Some((i, s.next_meaningful(i)?)))
        .filter(|&(_, name)| s.kind(name) == Kind::Ident)
        .collect();
    let mut names: Vec<Vec<u8>> = methods
        .iter()
        .map(|&(_, name)| s.at(name).value.to_ascii_lowercase())
        .collect();
    let tests: Vec<(usize, usize)> = methods
        .into_iter()
        .filter(|&(method, name)| is_test(s, method, name))
        .collect();
    let mut changed = false;
    let mut kept = Vec::new();
    for &(_, name) in tests.iter().rev() {
        let old = s.at(name).value.clone();
        let new = camel_case(&old);
        if new == old {
            continue;
        }
        let lower = new.to_ascii_lowercase();
        if names.contains(&lower) || is_used(s, &old) {
            kept.push(old);
            continue;
        }
        names.push(lower);
        s.set_value(name, new);
        changed = true;
    }
    for (method, _) in tests {
        if let Some(doc) =
            doc_comment_place(s, method).filter(|&doc| s.kind(doc) == Kind::DocComment)
        {
            let v = rename_depends(&s.at(doc).value, &kept);
            if v != s.at(doc).value {
                s.set_value(doc, v);
                changed = true;
            }
        }
    }
    changed
}

fn is_test(s: &Stream, method: usize, name: usize) -> bool {
    if s.at(name).value.starts_with(b"test") {
        return true;
    }
    let is_modifier =
        |i: usize| s.is_property_modifier(i) || s.is_any_keyword(Some(i), &[b"final", b"abstract"]);
    let mut before = s.prev_non_whitespace(method);
    while let Some(i) = before {
        let mut from = i;
        if let Some(start) = s.attribute_start_of(i) {
            if attribute_names(s, start, i).iter().any(|n| n == b"Test") {
                return true;
            }
            from = start;
        } else if !is_modifier(i) {
            break;
        }
        before = s.prev_non_whitespace(from);
    }
    doc_comment_place(s, method).is_some_and(|doc| {
        s.kind(doc) == Kind::DocComment && s.at(doc).value.windows(5).any(|part| part == b"@test")
    })
}

/// Something else than a declaration names the method: a call, or an
/// attribute like "#[Depends('test_a')]".
fn is_used(s: &Stream, name: &[u8]) -> bool {
    s.tokens().iter().enumerate().any(|(i, t)| match t.kind {
        Kind::Ident => {
            t.value.eq_ignore_ascii_case(name) && !s.is_keyword(s.prev_meaningful(i), b"function")
        }
        Kind::String => {
            let v = t.value.as_slice();
            v.len() == name.len() + 2 && v[1..=name.len()].eq_ignore_ascii_case(name)
        }
        _ => false,
    })
}

fn camel_case(name: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(name.len());
    for (i, &c) in name.iter().enumerate() {
        if c == b'_' {
            continue;
        }
        let starts_word = i > 0 && name[i - 1] == b'_';
        out.push(if starts_word {
            c.to_ascii_uppercase()
        } else {
            c
        });
    }
    out
}

/// Renames the first "@depends test_a" of each line, unless test_a is kept.
fn rename_depends(doc: &[u8], kept: &[Vec<u8>]) -> Vec<u8> {
    const TAG: &[u8] = b"@depends";
    let lines: Vec<Vec<u8>> = doc
        .split(|&c| c == b'\n')
        .map(|line| {
            let Some(at) = line.windows(TAG.len()).position(|part| part == TAG) else {
                return line.to_vec();
            };
            let is_space = |c: &u8| matches!(c, b' ' | b'\t' | b'\r');
            let count = |from: usize, space: bool| {
                let rest = line[from..].iter();
                from + rest.take_while(|c| is_space(c) == space).count()
            };
            let start = count(at + TAG.len(), true);
            let end = count(start, false);
            if kept.iter().any(|name| *name == line[start..end]) {
                return line.to_vec();
            }
            [&line[..start], &camel_case(&line[start..end]), &line[end..]].concat()
        })
        .collect();
    lines.join(&b'\n')
}
