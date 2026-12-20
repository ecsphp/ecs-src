use super::blank_line_between_import_groups::{ImportKind, import};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Token;

/// Sorts imports by name, whether they are of classes, functions or constants.
pub struct OrderedImports;

impl Fixer for OrderedImports {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\OrderedImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/OrderedImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -30
    }

    /// Without options it mixes the kinds of imports, against PSR-12.
    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            let run = import_run(s, i);
            i = run.last().map_or(i, |import| import.end) + 1;
            changed |= run.len() > 1 && sort(s, &run);
        }
        changed
    }
}

struct Import {
    name: Vec<u8>,
    start: usize,
    end: usize,
}

/// The imports from i on that have only whitespace between them.
fn import_run(s: &Stream, i: usize) -> Vec<Import> {
    let mut run = Vec::new();
    let mut next = Some(i);
    while let Some(start) = next
        && let Some((end, kind)) = import(s, start)
    {
        let name = sort_name(s, start, end, kind);
        run.push(Import { name, start, end });
        next = s.next_non_whitespace(end);
    }
    run
}

/// The name in lower case, with separators that come before any letter.
fn sort_name(s: &Stream, start: usize, end: usize, kind: ImportKind) -> Vec<u8> {
    let mut first = s.next_non_whitespace(start).unwrap_or(end);
    if kind != ImportKind::Class {
        first = s.next_non_whitespace(first).unwrap_or(end);
    }
    let tokens = s.tokens()[first..end].iter();
    let name: Vec<u8> = tokens
        .filter(|t| !t.is_comment())
        .flat_map(|t| t.value.iter().copied())
        .collect();
    let name = String::from_utf8_lossy(name.trim_ascii()).to_lowercase();
    let separators = |c: char| {
        if c == '\\' || c.is_ascii_whitespace() {
            '\0'
        } else {
            c
        }
    };
    name.chars()
        .map(separators)
        .collect::<String>()
        .into_bytes()
}

/// Comments and whitespace between the imports stay where they are.
fn sort(s: &mut Stream, run: &[Import]) -> bool {
    let mut sorted: Vec<&Import> = run.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut tokens: Vec<Token> = Vec::new();
    for (n, import) in sorted.iter().enumerate() {
        if n > 0 {
            tokens.extend_from_slice(&s.tokens()[run[n - 1].end + 1..run[n].start]);
        }
        tokens.extend_from_slice(&s.tokens()[import.start..=import.end]);
    }
    let (first, last) = (run[0].start, run[run.len() - 1].end);
    let is_sorted = s.tokens()[first..=last]
        .iter()
        .map(|t| &t.value)
        .eq(tokens.iter().map(|t| &t.value));
    if !is_sorted {
        s.replace_range(first, last, tokens);
    }
    !is_sorted
}
