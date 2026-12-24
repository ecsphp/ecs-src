use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::calls::refers_to_function;
use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{TYPED_TAGS, is_class_name, tag_of, types_range};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::Imports;
use crate::json::Value;
use crate::stream::Stream;
use crate::symbols::{Symbols, is_reserved_type, name_tokens};
use crate::text::char_at;
use crate::token::{Kind, Token};
use crate::type_expression::members;

/// Imports global classes: "\Foo" -> "Foo" with "use Foo;". Each option is
/// Some(true) to import the names, Some(false) to write them with a "\" and
/// None to keep them.
#[derive(Clone, Copy)]
pub struct GlobalNamespaceImport {
    pub import_constants: Option<bool>,
    pub import_functions: Option<bool>,
    pub import_classes: Option<bool>,
}

impl Default for GlobalNamespaceImport {
    fn default() -> Self {
        GlobalNamespaceImport {
            import_constants: None,
            import_functions: None,
            import_classes: Some(true),
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        for (key, option) in [
            ("import_constants", &mut f.import_constants),
            ("import_functions", &mut f.import_functions),
            ("import_classes", &mut f.import_classes),
        ] {
            if let Some(value) = options.get(key) {
                *option = value.as_bool();
            }
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let imports_only_classes = self.import_constants.is_none()
            && self.import_functions.is_none()
            && self.import_classes == Some(true);
        if !imports_only_classes {
            return self.fix_kinds(s);
        }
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
        let Some(changes) = import_classes(s, &symbols) else {
            return false;
        };
        changes.apply(s, at)
    }
}

impl GlobalNamespaceImport {
    /// Constants, then functions, then classes: each sees what the one before
    /// changed.
    fn fix_kinds(&self, s: &mut Stream) -> bool {
        if !s.is_monolithic_php() {
            return false;
        }
        let is_candidate = {
            let symbols = Symbols::new(s);
            let has_name = |i: usize| {
                s.kind(i) == Kind::DocComment || s.is_punct(Some(i), b"\\") || symbols.is_import(i)
            };
            matches!(&symbols.scopes[..], [scope] if !scope.name.is_empty())
                && (0..s.len()).any(has_name)
        };
        if !is_candidate {
            return false;
        }
        let original = s.tokens().to_vec();
        let mut changed = false;
        // the kind and the names to import
        let mut imported: Vec<(&[u8], Vec<Vec<u8>>)> = Vec::new();
        let mut phase =
            |s: &mut Stream, run: &dyn Fn(&Stream, &Symbols, &mut Edits) -> Option<Names>| {
                let mut edits = Edits::default();
                let names = run(s, &Symbols::new(s), &mut edits);
                changed |= edits.apply(s);
                names
            };
        if let Some(import) = self.import_constants {
            if import {
                let names = phase(s, &|s, symbols, edits| {
                    Some(import_constants(s, symbols, edits))
                });
                imported.push((b"const", sorted(names)));
            } else {
                phase(s, &|s, symbols, edits| {
                    qualify(s, symbols, edits, UseKind::Const);
                    None
                });
            }
        }
        if let Some(import) = self.import_functions {
            if import {
                let names = phase(s, &|s, symbols, edits| {
                    Some(import_functions(s, symbols, edits))
                });
                imported.push((b"function", sorted(names)));
            } else {
                phase(s, &|s, symbols, edits| {
                    qualify(s, symbols, edits, UseKind::Function);
                    None
                });
            }
        }
        if self.import_classes == Some(false) {
            phase(s, &|s, symbols, edits| {
                qualify(s, symbols, edits, UseKind::Class);
                None
            });
        } else if self.import_classes == Some(true) {
            let Some(changes) = import_classes(s, &Symbols::new(s)) else {
                // PHP-CS-Fixer fails on the file, which stays as it was
                let end = s.len() - 1;
                s.replace_range(0, end, original);
                return false;
            };
            let mut edits = Edits::default();
            for (i, value) in changes.values {
                if value.is_empty() {
                    edits.removes.insert(i);
                } else {
                    edits.sets.insert(i, value);
                }
            }
            changed |= edits.apply(s);
            imported.push((b"class", sorted(Some(changes.imports))));
        }
        if imported.is_empty() {
            return changed;
        }
        let at = {
            let symbols = Symbols::new(s);
            insertion_point(s, &symbols, symbols.scopes[0].name_end)
        };
        // each kind goes in at the same place, so the last one ends up first
        imported.reverse();
        changed | at.is_some_and(|at| insert_imports(s, at, &imported))
    }
}

/// lowercase name -> name
type Names = HashMap<Vec<u8>, Vec<u8>>;

fn sorted(names: Option<Names>) -> Vec<Vec<u8>> {
    let mut names: Vec<Vec<u8>> = names.unwrap_or_default().into_values().collect();
    names.sort();
    names
}

/// Changes of one phase, made on the stream as it was before the phase.
#[derive(Default)]
struct Edits {
    sets: BTreeMap<usize, Vec<u8>>,
    removes: BTreeSet<usize>,
    /// The tokens that get a "\" before them
    qualifies: BTreeSet<usize>,
}

impl Edits {
    fn apply(self, s: &mut Stream) -> bool {
        let changed =
            !(self.sets.is_empty() && self.removes.is_empty() && self.qualifies.is_empty());
        for (i, value) in self.sets {
            s.set_value(i, value);
        }
        let all: BTreeSet<usize> = self.removes.union(&self.qualifies).copied().collect();
        for i in all.into_iter().rev() {
            if self.removes.contains(&i) {
                s.remove_at(i);
            } else {
                s.insert_at(i, Token::new(Kind::Punct, b"\\"));
            }
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UseKind {
    Class,
    Function,
    Const,
}

/// "use [function|const] Full\Name [as Short];", not one of a list.
struct Use {
    kind: UseKind,
    full: Vec<u8>,
    short: Vec<u8>,
    is_aliased: bool,
}

fn single_uses(s: &Stream, symbols: &Symbols) -> Vec<Use> {
    let mut uses = Vec::new();
    for i in (0..s.len()).filter(|&i| symbols.is_import(i)) {
        let ends = |&j: &usize| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag;
        let Some(end) = (i + 1..s.len()).find(ends) else {
            continue;
        };
        let opens_group =
            |j: usize| s.is_punct(Some(j), b"{") && s.is_punct(s.prev_meaningful(j), b"\\");
        if (i + 1..end).any(|j| s.is_punct(Some(j), b",") || opens_group(j)) {
            continue;
        }
        let first = s.next_meaningful(i);
        let kind = if s.is_keyword(first, b"function") {
            UseKind::Function
        } else if s.is_keyword(first, b"const") {
            UseKind::Const
        } else {
            UseKind::Class
        };
        let Some(start) = (i + 1..=end).find(|&j| symbols.is_name_part(j)) else {
            continue;
        };
        let (mut full, mut short, mut is_aliased) = (Vec::new(), Vec::new(), false);
        let mut at = Some(start);
        while let Some(j) = at.filter(|&j| j < end) {
            if symbols.is_name(Some(j)) {
                short = s.at(j).value.to_vec();
                if !is_aliased {
                    full.extend_from_slice(&short);
                }
            } else if s.is_punct(Some(j), b"\\") {
                full.push(b'\\');
            } else if s.is_keyword(Some(j), b"as") {
                is_aliased = true;
            }
            at = s.next_meaningful(j);
        }
        if !full.is_empty() && !short.is_empty() {
            uses.push(Use {
                kind,
                full,
                short,
                is_aliased,
            });
        }
    }
    uses
}

/// The global names that are imported, with their alias, and the short names
/// that other imports take. Constants keep their case, the others are lowercase.
struct UsedNames {
    global: HashMap<Vec<u8>, Option<Vec<u8>>>,
    other: HashSet<Vec<u8>>,
}

impl UsedNames {
    fn new(uses: &[Use], kind: UseKind, skip_aliased: bool) -> Self {
        let mut used = UsedNames {
            global: HashMap::new(),
            other: HashSet::new(),
        };
        for u in uses {
            if u.kind != kind || (skip_aliased && u.is_aliased) {
                continue;
            }
            let slashes = u.full.iter().take_while(|&&c| c == b'\\').count();
            let full = &u.full[slashes..];
            if full.contains(&b'\\') {
                used.other.insert(key(kind, &u.short));
                continue;
            }
            let alias = (u.short != full).then(|| u.short.clone());
            used.global.insert(key(kind, full), alias);
        }
        used
    }

    /// Drops the "\" of each usage whose name is free; returns the names to import.
    fn import(&self, s: &Stream, edits: &mut Edits, usages: &[usize], kind: UseKind) -> Names {
        let mut imports = Names::new();
        for &i in usages {
            let name = &s.at(i).value;
            let check = key(kind, name);
            if self.other.contains(&check) {
                continue;
            }
            match self.global.get(&check) {
                None => {
                    imports.insert(check, name.to_vec());
                }
                Some(Some(alias)) => {
                    edits.sets.insert(i, alias.clone());
                }
                Some(None) => {}
            }
            edits.removes.extend(s.prev_meaningful(i));
        }
        imports
    }
}

fn key(kind: UseKind, name: &[u8]) -> Vec<u8> {
    match kind {
        UseKind::Const => name.to_vec(),
        _ => name.to_ascii_lowercase(),
    }
}

/// The "const" at i declares a constant, it is not the one of "use const".
fn is_const_keyword(s: &Stream, symbols: &Symbols, i: usize) -> bool {
    if !symbols.is_keyword(Some(i), &[b"const"]) {
        return false;
    }
    if s.prev_meaningful(i).is_some_and(|p| symbols.is_import(p)) {
        return false;
    }
    // in a group import the next "=", "(" or "}" is the "}" of the group
    let is_reference = |j: usize| {
        s.is_punct(Some(j), b"&") && s.is_any_keyword(s.prev_meaningful(j), &[b"function", b"fn"])
    };
    let end =
        (i + 1..s.len()).find(|&j| s.is_any_punct(Some(j), &[b"=", b"(", b"}"]) || is_reference(j));
    let open = end
        .filter(|&end| s.is_punct(Some(end), b"}"))
        .and_then(|close| symbols.pair(close));
    !open.is_some_and(|open| s.is_punct(s.prev_meaningful(open), b"\\"))
}

/// "namespace\"
fn is_namespace_operator(s: &Stream, i: Option<usize>) -> bool {
    i.is_some_and(|i| {
        s.at(i).value.eq_ignore_ascii_case(b"namespace")
            && matches!(s.kind(i), Kind::Keyword | Kind::Ident)
            && s.is_punct(s.next_meaningful(i), b"\\")
            && !s.is_punct(s.prev_meaningful(i), b"\\")
    })
}

fn import_constants(s: &Stream, symbols: &Symbols, edits: &mut Edits) -> Names {
    let mut used = UsedNames::new(&single_uses(s, symbols), UseKind::Const, false);
    let mut i = 0;
    while i < s.len() {
        if symbols.is_classy(i) {
            let Some(close) = s.next_punct(i, &[b"{"]).and_then(|open| symbols.pair(open)) else {
                break;
            };
            i = close;
        } else if is_const_keyword(s, symbols, i) {
            let Some(name) = s.next_meaningful(i) else {
                break;
            };
            used.other.insert(s.at(name).value.to_vec());
            i = name;
        }
        i += 1;
    }
    let analyzer = Imports::find(s);
    let mut usages = Vec::new();
    for i in (0..s.len()).rev() {
        let name = s.at(i).value.as_slice();
        if !symbols.is_name(Some(i))
            || used.other.contains(name)
            || !analyzer.is_constant_invocation(s, i)
        {
            continue;
        }
        let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
        let Some(slash) = slash else {
            if !used.global.contains_key(name) {
                used.other.insert(name.to_vec());
            }
            continue;
        };
        let before = s.prev_meaningful(slash);
        // "use function \name;"
        let is_import = s.is_keyword(before, b"function")
            && before
                .and_then(|b| s.prev_meaningful(b))
                .is_some_and(|p| symbols.is_import(p));
        if !is_import && !is_namespace_operator(s, before) && !symbols.is_name(before) {
            usages.push(i);
        }
    }
    used.import(s, edits, &usages, UseKind::Const)
}

fn import_functions(s: &Stream, symbols: &Symbols, edits: &mut Edits) -> Names {
    let mut used = UsedNames::new(&single_uses(s, symbols), UseKind::Function, false);
    let mut declared = Vec::new();
    declared_functions(s, symbols, 0, s.len() - 1, &mut declared);
    for name in declared {
        used.other.insert(s.at(name).value.to_ascii_lowercase());
    }
    let mut usages = Vec::new();
    for i in (0..s.len()).rev() {
        if !symbols.is_name(Some(i)) {
            continue;
        }
        let name = s.at(i).value.to_ascii_lowercase();
        if used.other.contains(&name) || !refers_to_function(s, i) {
            continue;
        }
        if s.is_punct(s.prev_meaningful(i), b"\\") {
            usages.push(i);
        } else if !used.global.contains_key(&name) {
            used.other.insert(name);
        }
    }
    used.import(s, edits, &usages, UseKind::Function)
}

/// The names of the functions declared outside of classes in start..=end, and
/// of those declared in the bodies of methods.
fn declared_functions(
    s: &Stream,
    symbols: &Symbols,
    start: usize,
    end: usize,
    out: &mut Vec<usize>,
) {
    let mut i = start;
    while i <= end && i < s.len() {
        if symbols.is_classy(i) {
            let Some(open) = s.next_punct(i, &[b"{"]) else {
                return;
            };
            let Some(class_end) = symbols.pair(open) else {
                return;
            };
            let mut j = open;
            while j <= class_end {
                if symbols.is_function(j) {
                    let Some(body) = s.next_punct(j, &[b"{", b";"]) else {
                        break;
                    };
                    j = body;
                    if let Some(close) = symbols.pair(body).filter(|_| s.is_punct(Some(body), b"{"))
                    {
                        declared_functions(s, symbols, body, close, out);
                        j = close;
                    }
                }
                j += 1;
            }
            i = class_end;
        } else if symbols.is_function(i) {
            let Some(mut name) = s.next_meaningful(i) else {
                return;
            };
            if s.is_punct(Some(name), b"&") {
                let Some(next) = s.next_meaningful(name) else {
                    return;
                };
                name = next;
            }
            if symbols.is_name(Some(name)) {
                out.push(name);
            }
            i = name;
        }
        i += 1;
    }
}

/// Writes the names that are imported from the global namespace with a "\".
fn qualify(s: &Stream, symbols: &Symbols, edits: &mut Edits, kind: UseKind) {
    let used = UsedNames::new(&single_uses(s, symbols), kind, true);
    if used.global.is_empty() {
        return;
    }
    let analyzer = Imports::find(s);
    for i in (0..s.len()).rev() {
        if kind == UseKind::Class && s.kind(i) == Kind::DocComment {
            let doc = map_names(&s.at(i).value, &mut |name| {
                let is_imported = used.global.contains_key(&name.to_ascii_lowercase());
                is_imported.then(|| [b"\\", name].concat())
            });
            if let Some(doc) = doc {
                edits.sets.insert(i, doc);
            }
            continue;
        }
        if !symbols.is_name(Some(i))
            || !used.global.contains_key(&key(kind, &s.at(i).value))
            || s.is_punct(s.prev_meaningful(i), b"\\")
        {
            continue;
        }
        let is_usage = match kind {
            UseKind::Const => analyzer.is_constant_invocation(s, i),
            UseKind::Function => refers_to_function(s, i),
            UseKind::Class => symbols.is_class_reference(i),
        };
        if is_usage {
            edits.qualifies.insert(i);
        }
    }
}

/// The changes that import the global classes, None when PHP-CS-Fixer fails on
/// the file.
fn import_classes(s: &Stream, symbols: &Symbols) -> Option<Changes> {
    let mut changes = Changes::default();
    let mut taken = TakenNames::new(s, symbols);
    if taken.has_broken_literal {
        return None;
    }
    let references = qualified_references(s, symbols, &mut taken);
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
    Some(changes)
}

/// Adds "use [kind] name;" for the names at the index at.
fn insert_imports(s: &mut Stream, at: usize, imported: &[(&[u8], Vec<Vec<u8>>)]) -> bool {
    let mut tokens = Vec::new();
    for (kind, names) in imported {
        for name in names {
            tokens.extend([
                Token::new(Kind::Whitespace, b"\n"),
                Token::new(Kind::Keyword, b"use"),
                Token::new(Kind::Whitespace, b" "),
            ]);
            if *kind != b"class" {
                tokens.extend([
                    Token::new(Kind::Keyword, *kind),
                    Token::new(Kind::Whitespace, b" "),
                ]);
            }
            tokens.extend(name_tokens(name));
            tokens.push(Token::new(Kind::Punct, b";"));
        }
    }
    let breaks_line =
        at < s.len() && s.kind(at) == Kind::Whitespace && s.at(at).value.contains(&b'\n');
    if at < s.len() && !breaks_line {
        tokens.push(Token::new(Kind::Whitespace, b"\n"));
    }
    if tokens.is_empty() {
        return false;
    }
    s.insert_slice_at(at, tokens);
    true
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
        insert_imports(s, at, &[(b"class", sorted(Some(self.imports)))]) || changed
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
