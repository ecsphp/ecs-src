use std::collections::{BTreeMap, HashMap, HashSet};

use crate::doc_types::{class_name_end, is_class_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::symbols::{Scope, Symbols, is_reserved_type, name_tokens};
use crate::text::{char_at, is_pcre_space, skip_chars};
use crate::token::{Kind, Token};
use crate::type_expression::{identifier, map_types, skip_hspace, type_ends};

/// Writes class names as short as imports and the namespace allow.
pub struct FullyQualifiedStrictTypes;

impl Fixer for FullyQualifiedStrictTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/FullyQualifiedStrictTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        7
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let symbols = Symbols::new(s);
        let mut edits = BTreeMap::new();
        for scope in &symbols.scopes {
            let mut walk = Walk {
                s,
                symbols: &symbols,
                names: Names::new(&symbols, scope),
                edits: BTreeMap::new(),
            };
            walk.run(scope);
            edits.append(&mut walk.edits);
        }
        let changed = !edits.is_empty();
        for (start, (end, tokens)) in edits.into_iter().rev() {
            s.replace_range(start, end, tokens);
        }
        if changed {
            join_space(s);
        }
        changed
    }
}

/// Makes one token of space that other rules left in several.
fn join_space(s: &mut Stream) {
    for i in (1..s.len()).rev() {
        if s.kind(i) == Kind::Whitespace && s.kind(i - 1) == Kind::Whitespace {
            let joined = [s.at(i - 1).value.as_slice(), &s.at(i).value].concat();
            s.set_value(i - 1, joined);
            s.remove_at(i);
        }
    }
}

/// What a short name refers to.
struct Names {
    namespace: Vec<u8>,
    /// lowercase short name -> full name
    full_by_short: HashMap<Vec<u8>, Vec<u8>>,
    short_by_full: HashMap<Vec<u8>, Vec<u8>>,
    /// The same with the last part of the full name in lowercase.
    short_by_lower: HashMap<Vec<u8>, Vec<u8>>,
    /// Names of @template and @type by the depth of braces they are known in.
    local: BTreeMap<usize, HashSet<Vec<u8>>>,
}

impl Names {
    fn new(symbols: &Symbols, scope: &Scope) -> Self {
        // an import that is repeated only counts with its last alias
        let mut imports: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        for import in symbols.class_imports(scope) {
            match imports.iter_mut().find(|(full, _)| *full == import.full) {
                Some((_, short)) => *short = import.short,
                None => imports.push((import.full, import.short)),
            }
        }
        let mut names = Names {
            namespace: scope.name.clone(),
            full_by_short: HashMap::new(),
            short_by_full: HashMap::new(),
            short_by_lower: HashMap::new(),
            local: BTreeMap::new(),
        };
        for (full, short) in imports {
            let lower = lowercase_last(&full);
            names.short_by_lower.insert(lower, short.clone());
            let key = short.to_ascii_lowercase();
            names.full_by_short.insert(key, full.clone());
            names.short_by_full.insert(full, short);
        }
        names
    }

    fn is_reserved(&self, name: &[u8]) -> bool {
        !name.contains(&b'\\')
            && (is_reserved_type(name) || self.local.values().any(|names| names.contains(name)))
    }

    /// The full name of the class, without a leading "\".
    fn resolve(&self, name: &[u8]) -> Vec<u8> {
        if let Some(full) = name.strip_prefix(b"\\") {
            return full.to_vec();
        }
        if self.is_reserved(name) {
            return name.to_vec();
        }
        let (first, rest) = name.split_at(first_part(name).len());
        match self.full_by_short.get(&first.to_ascii_lowercase()) {
            Some(full) => [full.as_slice(), rest].concat(),
            None => self.in_namespace(name),
        }
    }

    fn in_namespace(&self, name: &[u8]) -> Vec<u8> {
        if self.namespace.is_empty() {
            return name.to_vec();
        }
        [self.namespace.as_slice(), b"\\", name].concat()
    }

    fn is_imported(&self, name: &[u8]) -> bool {
        let first = first_part(name).to_ascii_lowercase();
        self.full_by_short.contains_key(&first)
    }

    /// The shortest name for the full one.
    fn shorten(&self, full: &[u8]) -> Vec<u8> {
        if self.is_reserved(full) {
            return full.to_vec();
        }
        let slashes = |v: &[u8]| v.iter().filter(|&&c| c == b'\\').count();
        let mut in_namespace = None;
        let mut min = 0;
        if !self.namespace.is_empty()
            && let Some(rest) = full
                .strip_prefix(self.namespace.as_slice())
                .and_then(|rest| rest.strip_prefix(b"\\"))
            && !self.is_imported(rest)
            && !self.is_reserved(rest)
        {
            in_namespace = Some(rest.to_vec());
            min = slashes(&self.namespace) + 1;
        }
        let mut start = full;
        for depth in (min..=slashes(full)).rev() {
            if let Some(short) = self.short_by_full.get(start) {
                let name = [short.as_slice(), &full[start.len()..]].concat();
                if !self.is_reserved(&name) {
                    return name;
                }
            }
            if depth > 0 {
                let slash = start.iter().rposition(|&c| c == b'\\').unwrap_or(0);
                start = &start[..slash];
            }
        }
        if let Some(name) = in_namespace {
            return name;
        }
        let short = self.short_by_lower.get(&lowercase_last(full));
        if let Some(short) = short.filter(|short| !self.is_reserved(short)) {
            return short.clone();
        }
        if !self.namespace.is_empty() || self.is_imported(full) {
            return [b"\\", full].concat();
        }
        full.to_vec()
    }

    /// A shorter way to write the name.
    fn short_name(&self, name: &[u8]) -> Option<Vec<u8>> {
        let short = self.shorten(&self.resolve(name));
        (short != name).then_some(short)
    }

    /// Shortens the class names in a phpdoc type.
    fn short_type(&self, types: &[u8]) -> Option<Vec<u8>> {
        map_types(types, &mut |ty| {
            let is_class = is_class_name(ty) && ty != b"min" && ty != b"max";
            is_class.then(|| self.short_name(ty)).flatten()
        })
    }
}

fn first_part(name: &[u8]) -> &[u8] {
    let end = name.iter().position(|&c| c == b'\\');
    &name[..end.unwrap_or(name.len())]
}

fn lowercase_last(name: &[u8]) -> Vec<u8> {
    let start = name
        .iter()
        .rposition(|&c| c == b'\\')
        .map_or(0, |at| at + 1);
    [&name[..start], &name[start..].to_ascii_lowercase()].concat()
}

/// Looks for class names the way applyFix() does.
struct Walk<'a> {
    s: &'a Stream,
    symbols: &'a Symbols<'a>,
    names: Names,
    /// start -> end and the tokens to write
    edits: BTreeMap<usize, (usize, Vec<Token>)>,
}

impl Walk<'_> {
    fn run(&mut self, scope: &Scope) {
        let (s, symbols) = (self.s, self.symbols);
        let mut depth = 0;
        for i in scope.start..scope.end {
            let at = Some(i);
            match s.kind(i) {
                Kind::Punct => match s.at(i).value.as_slice() {
                    b"{" => depth += 1,
                    b"}" => {
                        self.names.local.remove(&depth);
                        depth = depth.saturating_sub(1);
                    }
                    b"::" => self.fix_previous(i),
                    b":" if symbols.is_type_colon(i) => self.fix_next(i),
                    _ => {}
                },
                Kind::Variable if symbols.is_name(s.prev_meaningful(i)) => self.fix_previous(i),
                Kind::AttributeStart => self.fix_attributes(i),
                Kind::Keyword if symbols.is_function(i) => self.fix_function(i),
                Kind::Keyword if symbols.is_keyword(at, &[b"catch"]) => {
                    if let Some(open) = s.next_meaningful(i) {
                        self.fix_list(open + 1, &[b"|"]);
                    }
                }
                Kind::Keyword if symbols.is_keyword(at, &[b"extends", b"implements"]) => {
                    self.fix_list(i + 1, &[b","]);
                }
                Kind::Keyword
                    if symbols.is_keyword(at, &[b"instanceof", b"new"])
                        || symbols.is_trait_use(i) =>
                {
                    self.fix_next(i);
                }
                Kind::DocComment => {
                    let local = local_names(&s.at(i).value);
                    self.names.local.entry(depth + 1).or_default().extend(local);
                    self.fix_doc(i);
                }
                _ => {}
            }
        }
    }

    /// Shortens the name from start to end.
    fn fix_name(&mut self, start: usize, end: usize) {
        let is_relative = |p: usize| self.s.at(p).value.eq_ignore_ascii_case(b"namespace");
        if self.s.prev_meaningful(start).is_some_and(is_relative)
            || !(start..=end).all(|i| self.symbols.is_name_part(i))
        {
            return;
        }
        let name: Vec<&[u8]> = self.s.tokens()[start..=end]
            .iter()
            .map(|t| t.value.as_slice())
            .collect();
        if let Some(short) = self.names.short_name(&name.concat()) {
            self.edits
                .entry(start)
                .or_insert((end, name_tokens(&short)));
        }
    }

    /// Shortens the name before i, which is no property: "$a->b::c()".
    fn fix_previous(&mut self, i: usize) {
        let mut start = i;
        let mut prev = self.s.prev_meaningful(i);
        let end = prev;
        while let Some(p) = prev.filter(|&p| self.symbols.is_name_part(p)) {
            start = p;
            prev = self.s.prev_meaningful(p);
        }
        if start < i
            && let Some(end) = end
            && !self.s.is_any_punct(prev, &[b"->", b"?->"])
        {
            self.fix_name(start, end);
        }
    }

    /// Shortens the name after i.
    fn fix_next(&mut self, i: usize) {
        let mut end = i;
        let start = self.s.next_meaningful(i);
        let mut next = start;
        while let Some(n) = next.filter(|&n| self.symbols.is_name_part(n)) {
            end = n;
            next = self.s.next_meaningful(n);
        }
        if let Some(start) = start.filter(|_| end > i) {
            self.fix_name(start, end);
        }
    }

    /// Shortens the names from i on that one of the separators joins.
    fn fix_list(&mut self, i: usize, separators: &[&[u8]]) {
        self.fix_next(i - 1);
        let mut next = i;
        while next < self.s.len()
            && (self.s.at(next).is_trivia()
                || self.symbols.is_name_part(next)
                || self.s.is_any_punct(Some(next), separators))
        {
            if self.s.is_any_punct(Some(next), separators) {
                self.fix_next(next);
            }
            next += 1;
        }
    }

    fn fix_attributes(&mut self, open: usize) {
        self.fix_next(open);
        let close = self.symbols.pair(open).unwrap_or(open);
        let mut i = open + 1;
        while i < close {
            if self.s.is_punct(Some(i), b"(") {
                i = self.symbols.pair(i).unwrap_or(close);
            } else if self.s.is_punct(Some(i), b",") {
                self.fix_next(i);
            }
            i += 1;
        }
    }

    /// Shortens the types of the parameters and of what is returned.
    fn fix_function(&mut self, i: usize) {
        let s = self.s;
        let Some(open) = s.next_punct(i, &[b"("]) else {
            return;
        };
        let Some(mut close) = self.symbols.pair(open) else {
            return;
        };
        let mut start = open + 1;
        let mut in_type = true;
        let mut j = open + 1;
        while j < close {
            let is_open = s.kind(j) == Kind::AttributeStart
                || s.is_any_punct(Some(j), &[b"[", b"{"])
                || (!in_type && s.is_punct(Some(j), b"("));
            if is_open {
                j = self.symbols.pair(j).filter(|&end| end > j).unwrap_or(j);
                if in_type {
                    start = j + 1;
                }
            } else if s.kind(j) == Kind::Variable {
                if in_type {
                    self.fix_type(start, j);
                }
                in_type = false;
            } else if s.is_punct(Some(j), b",") {
                start = j + 1;
                in_type = true;
            }
            j += 1;
        }
        if let Some(variables) = self.symbols.closure_use(close) {
            let Some(end) = s
                .next_punct(variables, &[b"("])
                .and_then(|open| self.symbols.pair(open))
            else {
                return;
            };
            close = end;
        }
        let colon = s
            .next_meaningful(close)
            .filter(|&colon| self.symbols.is_type_colon(colon));
        if let Some(colon) = colon
            && let Some(end) = s.next_punct(colon, &[b"{", b";", b"=>"])
        {
            self.fix_type(colon + 1, end);
        }
    }

    /// Shortens each name in the type between start and end.
    fn fix_type(&mut self, start: usize, end: usize) {
        let mut i = start;
        while i < end {
            if !self.symbols.is_name_part(i) {
                i += 1;
                continue;
            }
            let mut last = i;
            while let Some(next) = self
                .s
                .next_meaningful(last)
                .filter(|&next| next < end && self.symbols.is_name_part(next))
            {
                last = next;
            }
            self.fix_name(i, last);
            i = last + 1;
        }
    }

    fn fix_doc(&mut self, i: usize) {
        let old = &self.s.at(i).value;
        let new = replace_types(old, &self.names);
        let new = replace_seen_members(&new, &self.names);
        if new != *old {
            let token = Token::new(Kind::DocComment, new);
            self.edits.insert(i, (i, vec![token]));
        }
    }
}

/// The "phpdoc_tags" option.
const TAGS: &[&[u8]] = &[
    b"param",
    b"phpstan-param",
    b"phpstan-property",
    b"phpstan-property-read",
    b"phpstan-property-write",
    b"phpstan-return",
    b"phpstan-var",
    b"property",
    b"property-read",
    b"property-write",
    b"psalm-param",
    b"psalm-property",
    b"psalm-property-read",
    b"psalm-property-write",
    b"psalm-return",
    b"psalm-var",
    b"return",
    b"see",
    b"throws",
    b"var",
];

/// The tag after the "*" or "{" at i, with what follows: its start, its end and
/// the start of the text.
fn tag_after(v: &[u8], i: usize) -> Option<(usize, usize, usize)> {
    if !matches!(v[i], b'*' | b'{') {
        return None;
    }
    let at = skip_hspace(v, i + 1);
    let end = skip_chars(v, at, |c| !is_pcre_space(c));
    let text = skip_hspace(v, end);
    (v.get(at) == Some(&b'@') && end > at + 1 && text > end).then_some((at + 1, end, text))
}

/// No text follows at i, "}" aside.
fn ends_text(v: &[u8], i: usize) -> bool {
    char_at(v, i).is_none_or(|c| c == '}' || is_pcre_space(c))
}

/// Names of types that the doc comment declares with @template or @type.
fn local_names(doc: &[u8]) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    for i in 0..doc.len() {
        let Some((start, end, text)) = tag_after(doc, i) else {
            continue;
        };
        let tag = doc[start..end].to_ascii_lowercase();
        let tag = [&b"psalm-"[..], b"phpstan-"]
            .iter()
            .find_map(|prefix| tag.strip_prefix(*prefix))
            .unwrap_or(&tag);
        let declares = matches!(
            tag,
            b"template"
                | b"template-covariant"
                | b"template-contravariant"
                | b"type"
                | b"import-type"
        );
        if declares
            && doc[i] == b'*'
            && let Some(end) = identifier(doc, text)
            && char_at(doc, end).is_none_or(is_pcre_space)
        {
            names.push(doc[text..end].to_vec());
        }
    }
    names
}

/// Shortens the types after the tags.
fn replace_types(doc: &[u8], names: &Names) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    let mut done = 0;
    let mut i = 0;
    while i < doc.len() {
        if let Some((start, tag_end, text)) = tag_after(doc, i)
            && let Some(end) = type_ends(doc, text)
                .into_iter()
                .find(|&end| ends_text(doc, end))
        {
            if TAGS.contains(&&doc[start..tag_end])
                && let Some(types) = names.short_type(&doc[text..end])
            {
                out.extend_from_slice(&doc[done..text]);
                out.extend(types);
                done = end;
            }
            i = end;
            continue;
        }
        i += 1;
    }
    out.extend_from_slice(&doc[done..]);
    out
}

/// Shortens the class in "@see Foo::bar()" and "@see Foo::$bar".
fn replace_seen_members(doc: &[u8], names: &Names) -> Vec<u8> {
    let is_word = |c: char| c == '_' || c.is_alphanumeric();
    let mut out = Vec::with_capacity(doc.len());
    let mut done = 0;
    for i in 0..doc.len() {
        let Some((start, tag_end, text)) = tag_after(doc, i).filter(|_| i >= done) else {
            continue;
        };
        let Some(end) = class_name_end(doc, text).filter(|&end| doc[end..].starts_with(b"::"))
        else {
            continue;
        };
        let member = end + 2;
        let is_member = if doc.get(member) == Some(&b'$') {
            let member_end = skip_chars(doc, member + 1, is_word);
            member_end > member + 1 && ends_text(doc, member_end)
        } else {
            let member_end = skip_chars(doc, member, is_word);
            member_end > member
                && doc[member_end..].starts_with(b"()")
                && ends_text(doc, member_end + 2)
        };
        if is_member
            && &doc[start..tag_end] == b"see"
            && let Some(class) = names.short_type(&doc[text..end])
        {
            out.extend_from_slice(&doc[done..text]);
            out.extend(class);
            done = end;
        }
    }
    out.extend_from_slice(&doc[done..]);
    out
}
