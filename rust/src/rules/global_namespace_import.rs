use std::collections::{BTreeMap, HashMap, HashSet};

use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{TYPED_TAGS, is_class_name, tag_of, types_range};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::symbols::{Symbols, is_reserved_type, name_tokens};
use crate::text::char_at;
use crate::token::{Kind, Token};
use crate::type_expression::members;

/// Imports global classes: "\Foo" -> "Foo" with "use Foo;".
pub struct GlobalNamespaceImport;

impl Fixer for GlobalNamespaceImport {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/GlobalNamespaceImportFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_candidate = |t: &Token| t.kind == Kind::DocComment || t.is(Kind::Punct, b"\\");
        if !s.tokens().iter().any(is_candidate) || !s.is_monolithic_php() {
            return false;
        }
        let symbols = Symbols::new(s);
        let [scope] = &symbols.scopes[..] else {
            return false;
        };
        if scope.name.is_empty() {
            return false;
        }
        let Some(at) = insertion_point(s, &symbols, scope.name_end) else {
            return false;
        };
        let mut changes = Changes::default();
        let mut taken = TakenNames::new(s, &symbols);
        if taken.has_broken_literal {
            return false;
        }
        let references = qualified_references(s, &symbols, &mut taken);
        for i in (0..s.len()).filter(|&i| s.kind(i) == Kind::DocComment) {
            let doc = map_names(&s.at(i).value, &mut |name| {
                let name = name.strip_prefix(b"\\")?;
                let is_class = is_class_name(name) && !name.contains(&b'\\');
                if !is_class || is_reserved_type(name) {
                    return None;
                }
                taken.import(name, &mut changes.imports)
            });
            if let Some(doc) = doc {
                changes.values.insert(i, doc);
            }
        }
        for i in references {
            let name = &s.at(i).value;
            if let (Some(short), Some(slash)) = (
                taken.import(name, &mut changes.imports),
                s.prev_meaningful(i),
            ) {
                changes.values.insert(i, short);
                changes.values.insert(slash, Vec::new());
            }
        }
        changes.apply(s, at)
    }
}

#[derive(Default)]
struct Changes {
    /// index -> new value
    values: BTreeMap<usize, Vec<u8>>,
    /// lowercase name -> name
    imports: HashMap<Vec<u8>, Vec<u8>>,
}

impl Changes {
    fn apply(self, s: &mut Stream, at: usize) -> bool {
        let changed = !self.values.is_empty();
        for (i, v) in self.values {
            if v.is_empty() {
                s.clear(i);
            } else {
                s.set_value(i, v);
            }
        }
        let mut names: Vec<Vec<u8>> = self.imports.into_values().collect();
        names.sort();
        let mut tokens = Vec::new();
        for name in &names {
            tokens.extend([
                Token::new(Kind::Whitespace, b"\n"),
                Token::new(Kind::Keyword, b"use"),
                Token::new(Kind::Whitespace, b" "),
            ]);
            tokens.extend(name_tokens(name));
            tokens.push(Token::new(Kind::Punct, b";"));
        }
        let breaks_line =
            at < s.len() && s.kind(at) == Kind::Whitespace && s.at(at).value.contains(&b'\n');
        if at < s.len() && !breaks_line {
            tokens.push(Token::new(Kind::Whitespace, b"\n"));
        }
        if tokens.is_empty() {
            return changed;
        }
        s.insert_slice_at(at, tokens);
        true
    }
}

/// After the last import of one name, or after the namespace declaration.
fn insertion_point(s: &Stream, symbols: &Symbols, name_end: usize) -> Option<usize> {
    let ends = |&j: &usize| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag;
    let is_single = |&(start, end): &(usize, usize)| {
        !(start..end).any(|j| s.is_any_punct(Some(j), &[b",", b"{"]))
    };
    let last = (0..s.len())
        .rev()
        .filter(|&i| symbols.is_import(i))
        .filter_map(|i| Some((i, (i + 1..s.len()).find(ends)?)))
        .find(is_single)
        .map_or(name_end, |(_, end)| end);
    (s.kind(last) != Kind::CloseTag).then_some(last + 1)
}

/// The short names that are in use, all lowercase.
struct TakenNames {
    /// Imported global classes, with their alias.
    global: HashMap<Vec<u8>, Option<Vec<u8>>>,
    other: HashSet<Vec<u8>>,
    /// PHP-CS-Fixer fails on a type like '\ '.
    has_broken_literal: bool,
}

impl TakenNames {
    fn new(s: &Stream, symbols: &Symbols) -> Self {
        let mut taken = TakenNames {
            global: HashMap::new(),
            other: HashSet::new(),
            has_broken_literal: false,
        };
        for import in symbols.class_imports(&symbols.scopes[0]) {
            let short = import.short.to_ascii_lowercase();
            // PHP-CS-Fixer overlooks the imports in a list
            if !import.is_single || import.full.contains(&b'\\') {
                taken.other.insert(short);
                continue;
            }
            let alias = (import.short != import.full).then_some(import.short);
            if alias.is_some() {
                taken.other.insert(short);
            }
            let full = import.full.to_ascii_lowercase();
            taken.global.insert(full, alias);
        }
        for i in 0..s.len() {
            if s.kind(i) == Kind::DocComment {
                map_names(&s.at(i).value, &mut |name| {
                    if matches!(name[0], b'\'' | b'"') {
                        let text = name.trim_ascii_end();
                        let text = text[1..].strip_suffix(&name[..1]).unwrap_or(&text[1..]);
                        taken.has_broken_literal |= text.trim_ascii_end().ends_with(b"\\");
                    } else if !name.contains(&b'\\') {
                        taken.take(name);
                    }
                    None
                });
            } else if symbols.is_classy(i)
                && let Some(name) = s.next_meaningful(i).filter(|&n| symbols.is_name(Some(n)))
            {
                taken.other.insert(s.at(name).value.to_ascii_lowercase());
            }
        }
        taken
    }

    /// The unqualified name is in use, so it cannot be imported from now on.
    fn take(&mut self, name: &[u8]) {
        let name = name.to_ascii_lowercase();
        if !self.global.contains_key(&name) {
            self.other.insert(name);
        }
    }

    /// The short name for the global class, which imports may get.
    fn import(&self, name: &[u8], imports: &mut HashMap<Vec<u8>, Vec<u8>>) -> Option<Vec<u8>> {
        let key = name.to_ascii_lowercase();
        if self.other.contains(&key) {
            return None;
        }
        match self.global.get(&key) {
            Some(alias) => Some(alias.clone().unwrap_or_else(|| name.to_vec())),
            None => {
                imports.insert(key, name.to_vec());
                Some(name.to_vec())
            }
        }
    }
}

/// The names in "\Foo" that refer to classes. Takes those without the "\".
fn qualified_references(s: &Stream, symbols: &Symbols, taken: &mut TakenNames) -> Vec<usize> {
    let mut references = Vec::new();
    for i in (0..s.len()).rev() {
        if !symbols.is_name(Some(i))
            || taken.other.contains(&s.at(i).value.to_ascii_lowercase())
            || !symbols.is_class_reference(i)
        {
            continue;
        }
        let slash = s.prev_meaningful(i);
        if !s.is_punct(slash, b"\\") {
            taken.take(&s.at(i).value);
            continue;
        }
        let before = slash.and_then(|slash| s.prev_meaningful(slash));
        let is_relative = symbols.is_name(before)
            || before.is_some_and(|p| s.at(p).value.eq_ignore_ascii_case(b"namespace"));
        if !is_relative {
            references.push(i);
        }
    }
    references
}

/// Replaces the names in the types of the doc comment that map gives another
/// name for. None when nothing changes.
fn map_names(doc: &[u8], map: &mut impl FnMut(&[u8]) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let mut lines = split_lines(doc);
    let mut changed = false;
    for annotation in annotations(&lines) {
        let lines = &mut lines[annotation.start..=annotation.end];
        let content = lines.concat();
        let tag = tag_of(&lines[0]).to_vec();
        if !TYPED_TAGS.contains(&tag.as_slice()) {
            continue;
        }
        let Some((start, end)) = types_range(&content, &tag) else {
            continue;
        };
        let types = &content[start..end];
        let (parts, glue) = members(types);
        let mapped: Vec<Vec<u8>> = parts.iter().map(|part| map_words(part, map)).collect();
        if parts.iter().zip(&mapped).all(|(old, new)| old == new) {
            continue;
        }
        let old = split_lines(types);
        let new = split_lines(&mapped.join(&glue.unwrap_or(b'|')));
        if old.len() != new.len() {
            continue;
        }
        for ((line, old), new) in lines.iter_mut().zip(old).zip(new) {
            if let Some(at) = line.windows(old.len()).position(|part| part == old) {
                line.splice(at..at + old.len(), new);
            }
        }
        changed = true;
    }
    changed.then(|| lines.concat())
}

/// Maps each run of word characters and "\" that no ":" follows.
fn map_words(ty: &[u8], map: &mut impl FnMut(&[u8]) -> Option<Vec<u8>>) -> Vec<u8> {
    let word_len = |i: usize| {
        char_at(ty, i)
            .filter(|&c| matches!(c, '\\' | '_') || c.is_alphanumeric())
            .map_or(0, char::len_utf8)
    };
    let mut out = Vec::with_capacity(ty.len());
    let mut i = 0;
    while i < ty.len() {
        let mut end = i;
        if matches!(ty[i], b'\'' | b'"') {
            // a literal type has no names, but map gets it
            let close = ty[i + 1..].iter().position(|&c| c == ty[i]);
            end = close.map_or(ty.len(), |len| i + len + 2);
            map(&ty[i..end]);
            out.extend_from_slice(&ty[i..end]);
            i = end;
            continue;
        }
        while word_len(end) > 0 {
            end += word_len(end);
        }
        if end == i {
            out.push(ty[i]);
            i += 1;
            continue;
        }
        let word = &ty[i..end];
        let mapped = if ty.get(end) == Some(&b':') {
            None
        } else {
            map(word)
        };
        out.extend(mapped.unwrap_or_else(|| word.to_vec()));
        i = end;
    }
    out
}
