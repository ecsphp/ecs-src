//! What the names in a file refer to, like PHP-CS-Fixer's ClassyAnalyzer,
//! NamespacesAnalyzer and NamespaceUsesAnalyzer tell. It holds for the stream as
//! it was when read.

use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::{Kind, Token};

/// TypeAnalysis::RESERVED_TYPES
pub fn is_reserved_type(name: &[u8]) -> bool {
    matches!(
        name.to_ascii_lowercase().as_slice(),
        b"array"
            | b"bool"
            | b"callable"
            | b"false"
            | b"float"
            | b"int"
            | b"iterable"
            | b"list"
            | b"mixed"
            | b"never"
            | b"null"
            | b"object"
            | b"parent"
            | b"resource"
            | b"self"
            | b"static"
            | b"string"
            | b"true"
            | b"void"
    )
}

/// A namespace declaration, or the file as one namespace without a name.
pub struct Scope {
    pub name: Vec<u8>,
    /// The ";" or "{" after the name.
    pub name_end: usize,
    pub start: usize,
    pub end: usize,
}

/// An imported class.
pub struct ClassImport {
    /// Without a leading "\".
    pub full: Vec<u8>,
    pub short: Vec<u8>,
    /// "use" and ";" or "?>" of the statement
    pub start: usize,
    pub end: usize,
    /// The statement imports this name only.
    pub is_single: bool,
}

pub struct Symbols<'a> {
    s: &'a Stream,
    pairs: Vec<Option<usize>>,
    names: Vec<bool>,
    in_class: Vec<bool>,
    has_attributes: bool,
    pub scopes: Vec<Scope>,
}

impl<'a> Symbols<'a> {
    pub fn new(s: &'a Stream) -> Self {
        let mut symbols = Symbols {
            s,
            pairs: pairs(s),
            names: (0..s.len()).map(|i| is_name(s, i)).collect(),
            in_class: vec![false; s.len()],
            has_attributes: s.tokens().iter().any(|t| t.kind == Kind::AttributeStart),
            scopes: Vec::new(),
        };
        for i in 0..s.len() {
            if symbols.is_classy(i)
                && let Some(open) = symbols.class_open(i)
                && let Some(close) = symbols.pairs[open]
            {
                symbols.in_class[open + 1..close].fill(true);
            }
        }
        symbols.scopes = symbols.find_scopes();
        symbols
    }

    /// The bracket, brace or attribute delimiter that belongs to the one at i.
    pub fn pair(&self, i: usize) -> Option<usize> {
        self.pairs[i]
    }

    /// PHP and PHP-CS-Fixer see the token as a T_STRING.
    pub fn is_name(&self, i: Option<usize>) -> bool {
        i.is_some_and(|i| self.names[i])
    }

    pub fn is_name_part(&self, i: usize) -> bool {
        self.names[i] || self.s.is_punct(Some(i), b"\\")
    }

    /// One of the keywords, and not the name of an argument: "foo(class: 1)".
    pub fn is_keyword(&self, i: Option<usize>, words: &[&[u8]]) -> bool {
        self.s.is_any_keyword(i, words)
            && !i
                .and_then(|i| self.s.next_meaningful(i))
                .is_some_and(|next| self.s.is_named_argument_colon(next))
    }

    pub fn is_classy(&self, i: usize) -> bool {
        let at = Some(i);
        (self.is_keyword(at, &[b"class", b"interface", b"trait"])
            && !self.s.is_punct(self.s.prev_meaningful(i), b"::"))
            || (self.is_keyword(at, &[b"enum"])
                && self
                    .s
                    .next_meaningful(i)
                    .is_some_and(|next| self.s.kind(next) == Kind::Ident))
    }

    fn class_open(&self, i: usize) -> Option<usize> {
        let mut j = i + 1;
        while j < self.s.len() {
            if self.s.is_punct(Some(j), b"(") {
                j = self.pairs[j]?;
            } else if self.s.is_any_punct(Some(j), &[b"{", b";"]) {
                return Some(j).filter(|&j| self.s.is_punct(Some(j), b"{"));
            }
            j += 1;
        }
        None
    }

    fn is_closure_use(&self, i: usize) -> bool {
        self.is_keyword(Some(i), &[b"use"]) && self.s.is_punct(self.s.prev_meaningful(i), b")")
    }

    pub fn is_trait_use(&self, i: usize) -> bool {
        self.in_class[i] && self.is_keyword(Some(i), &[b"use"]) && !self.is_closure_use(i)
    }

    pub fn is_import(&self, i: usize) -> bool {
        !self.in_class[i] && self.is_keyword(Some(i), &[b"use"]) && !self.is_closure_use(i)
    }

    fn opens_group(&self, i: usize) -> bool {
        self.s.is_punct(Some(i), b"{") && self.s.is_punct(self.s.prev_meaningful(i), b"\\")
    }

    /// The keyword "function" of a function, not of an import.
    pub fn is_function(&self, i: usize) -> bool {
        self.is_keyword(Some(i), &[b"function"]) && !self.imports_kind(i)
    }

    fn imports_kind(&self, i: usize) -> bool {
        if self.s.prev_meaningful(i).is_some_and(|p| self.is_import(p)) {
            return true;
        }
        let end = (i + 1..self.s.len())
            .find(|&j| self.s.is_any_punct(Some(j), &[b"=", b"(", b"}"]) || self.is_reference(j));
        self.s.is_punct(end, b"}")
            && end
                .and_then(|close| self.pairs[close])
                .is_some_and(|open| self.opens_group(open))
    }

    /// The "&" of "function &foo()"
    fn is_reference(&self, i: usize) -> bool {
        self.s.is_punct(Some(i), b"&")
            && self.is_keyword(self.s.prev_meaningful(i), &[b"function", b"fn"])
    }

    fn is_namespace_operator(&self, i: usize) -> bool {
        self.s.at(i).value.eq_ignore_ascii_case(b"namespace")
            && self.s.is_punct(self.s.next_meaningful(i), b"\\")
            && !self.s.is_punct(self.s.prev_meaningful(i), b"\\")
    }

    fn is_namespace(&self, i: usize) -> bool {
        self.is_keyword(Some(i), &[b"namespace"]) && !self.is_namespace_operator(i)
    }

    /// The "use (" of the closure whose parameters end at close.
    pub fn closure_use(&self, close: usize) -> Option<usize> {
        self.s
            .next_meaningful(close)
            .filter(|&next| self.is_closure_use(next))
    }

    /// The ":" at i goes before a return type or the type of an enum.
    pub fn is_type_colon(&self, i: usize) -> bool {
        if !self.s.is_punct(Some(i), b":") {
            return false;
        }
        let Some(end) = self.s.prev_meaningful(i) else {
            return false;
        };
        if self.is_keyword(self.s.prev_meaningful(end), &[b"enum"]) {
            return true;
        }
        let Some(open) = self.pairs[end].filter(|_| self.s.is_punct(Some(end), b")")) else {
            return false;
        };
        let mut before = self.s.prev_meaningful(open);
        if self.is_name(before) {
            before = before.and_then(|name| self.s.prev_meaningful(name));
        }
        self.is_keyword(before, &[b"function", b"fn"])
            || before.is_some_and(|p| self.is_reference(p) || self.is_closure_use(p))
    }

    /// The "|" or "&" at i joins two types.
    pub fn joins_types(&self, i: usize) -> bool {
        if self.s.is_punct(Some(i), b"&") {
            let next = self.s.next_meaningful(i);
            if self.is_reference(i) || self.is_variable(next) || self.s.is_punct(next, b"...") {
                return false;
            }
        } else if !self.s.is_punct(Some(i), b"|") {
            return false;
        }
        let is_type_part = |&j: &usize| {
            self.s.at(j).is_trivia()
                || self.names[j]
                || self
                    .s
                    .is_any_punct(Some(j), &[b"|", b"&", b"(", b")", b"\\"])
                || self.is_type_keyword(Some(j))
        };
        let before = (0..i).rev().find(|j| !is_type_part(j));
        if before.is_some_and(|p| {
            self.is_keyword(before, &[b"catch"])
                || self.is_type_colon(p)
                || (self.is_keyword(before, &[b"const"]) && !self.imports_kind(p))
        }) {
            return true;
        }
        let after = (i + 1..self.s.len()).find(|j| !is_type_part(j));
        if !self.is_variable(after) {
            return self.s.is_punct(after, b"...");
        }
        let last = after.and_then(|after| self.s.prev_meaningful(after));
        if self.s.is_punct(last, b"&") {
            return self.is_in_signature(i);
        }
        self.s.is_any_punct(last, &[b")", b"\\"])
            || self.is_name(last)
            || self.is_type_keyword(last)
    }

    fn is_variable(&self, i: Option<usize>) -> bool {
        i.is_some_and(|i| self.s.kind(i) == Kind::Variable)
    }

    fn is_type_keyword(&self, i: Option<usize>) -> bool {
        self.is_keyword(i, &[b"callable", b"static"])
            || (self.is_keyword(i, &[b"array"])
                && !self
                    .s
                    .is_punct(i.and_then(|i| self.s.next_meaningful(i)), b"("))
    }

    /// The closest statement before i is a function that has begun.
    fn is_in_signature(&self, i: usize) -> bool {
        (0..i)
            .rev()
            .find_map(|j| {
                let ends = self.s.is_any_punct(Some(j), &[b"{", b"}", b";"])
                    || matches!(self.s.kind(j), Kind::CloseTag | Kind::OpenTag);
                let begins = self.is_keyword(Some(j), &[b"fn"]) || self.is_function(j);
                (ends || begins).then_some(begins)
            })
            .unwrap_or(false)
    }

    fn is_nullable_type(&self, i: usize) -> bool {
        let Some(prev) = self
            .s
            .prev_meaningful(i)
            .filter(|_| self.s.is_punct(Some(i), b"?"))
        else {
            return false;
        };
        let at = Some(prev);
        if self.is_keyword(at, &[b"static"]) {
            return !self.is_keyword(self.s.prev_meaningful(prev), &[b"instanceof"]);
        }
        self.s.is_any_punct(at, &[b"(", b","])
            || self.is_type_colon(prev)
            || self.s.kind(prev) == Kind::AttributeEnd
            || self.s.is_property_modifier(prev)
            || self.is_keyword(at, &[b"abstract", b"final", b"const"])
    }

    /// The name at i is the class of an attribute, not a part of its arguments.
    fn is_attribute(&self, i: usize) -> bool {
        if !self.has_attributes {
            return false;
        }
        let start = (0..i).rev().find(|&j| {
            matches!(
                self.s.kind(j),
                Kind::AttributeStart | Kind::AttributeEnd | Kind::Variable | Kind::OpenTag
            ) || self.s.is_any_punct(Some(j), &[b";", b"{"])
                || self.is_function(j)
                || self.is_keyword(Some(j), &[b"private", b"protected", b"public", b"return"])
        });
        let Some(start) = start.filter(|&start| self.s.kind(start) == Kind::AttributeStart) else {
            return false;
        };
        let count = |v: &[u8]| (start..i).filter(|&j| self.s.is_punct(Some(j), v)).count();
        count(b"(") == count(b")")
    }

    /// ClassyAnalyzer::isClassyInvocation
    pub fn is_class_reference(&self, i: usize) -> bool {
        if !self.names[i] || is_reserved_type(&self.s.at(i).value) {
            return false;
        }
        let next = self.s.next_meaningful(i);
        if self.s.is_punct(next, b"\\") {
            return false;
        }
        if self.s.is_any_punct(next, &[b"::", b"..."])
            || self.is_variable(next)
            || next.is_some_and(|next| self.joins_types(next))
        {
            return true;
        }
        let skip_names = |mut prev: Option<usize>, accepts_comma: bool| {
            while let Some(p) = prev
                && (self.is_name_part(p)
                    || self.is_namespace_operator(p)
                    || (accepts_comma && self.s.is_punct(prev, b",")))
            {
                prev = self.s.prev_meaningful(p);
            }
            prev
        };
        let prev = skip_names(self.s.prev_meaningful(i), false);
        let starts_type = self.is_keyword(
            prev,
            &[
                b"extends",
                b"instanceof",
                b"insteadof",
                b"implements",
                b"new",
            ],
        ) || prev.is_some_and(|p| {
            self.is_nullable_type(p)
                || self.joins_types(p)
                || self.is_type_colon(p)
                || self.is_trait_use(p)
        });
        let is_caught = || {
            self.s.is_punct(next, b")")
                && self.s.is_punct(prev, b"(")
                && self.is_keyword(
                    prev.and_then(|open| self.s.prev_meaningful(open)),
                    &[b"catch"],
                )
        };
        if starts_type || is_caught() || self.is_attribute(i) {
            return true;
        }
        if self.s.is_punct(next, b"&")
            && self.is_variable(next.and_then(|next| self.s.next_meaningful(next)))
        {
            return prev.is_some_and(|p| self.is_in_signature(p + 1));
        }
        if !self.s.is_punct(prev, b",") {
            return false;
        }
        let list = skip_names(prev, true);
        self.is_keyword(list, &[b"implements"]) || list.is_some_and(|p| self.is_trait_use(p))
    }

    /// NamespacesAnalyzer::getDeclarations
    fn find_scopes(&self) -> Vec<Scope> {
        let s = self.s;
        let mut scopes = Vec::new();
        let mut i = 1;
        while i < s.len() {
            if !self.is_namespace(i) {
                i += 1;
                continue;
            }
            let Some(name_end) = s.next_punct(i, &[b";", b"{"]) else {
                break;
            };
            let end = if s.is_punct(Some(name_end), b"{") {
                self.pairs[name_end]
            } else {
                (name_end + 1..s.len())
                    .find(|&j| self.is_namespace(j))
                    .map(|next| next - 1)
            };
            let end = end.unwrap_or(s.len() - 1);
            let name: Vec<&[u8]> = s.tokens()[i + 1..name_end]
                .iter()
                .map(|t| t.value.as_slice())
                .collect();
            scopes.push(Scope {
                name: trim_space(&name.concat()).to_vec(),
                name_end,
                start: i,
                end,
            });
            i = end + 1;
        }
        let is_open_tag = |t: &Token| t.kind == Kind::OpenTag && t.value != b"<?=";
        if scopes.is_empty() && s.tokens().iter().any(is_open_tag) {
            let start = usize::from(s.kind(0) == Kind::InlineHtml);
            scopes.push(Scope {
                name: Vec::new(),
                name_end: start,
                start,
                end: s.len() - 1,
            });
        }
        scopes
    }

    /// The classes that the namespace imports.
    pub fn class_imports(&self, scope: &Scope) -> Vec<ClassImport> {
        let s = self.s;
        let mut imports = Vec::new();
        for start in (scope.start..=scope.end).filter(|&i| self.is_import(i)) {
            let ends = |&j: &usize| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag;
            let first = s.next_meaningful(start);
            if s.is_any_keyword(first, &[b"function", b"const"]) {
                continue;
            }
            let Some(end) = (start + 1..s.len()).find(ends) else {
                continue;
            };
            let names = self.imported_names(start, end);
            let is_single = !(start..end).any(|j| s.is_punct(Some(j), b",") || self.opens_group(j));
            imports.extend(names.into_iter().map(|(full, short)| ClassImport {
                full,
                short,
                start,
                end,
                is_single,
            }));
        }
        imports
    }

    /// The full and the short name of each class that the statement imports.
    fn imported_names(&self, start: usize, end: usize) -> Vec<(Vec<u8>, Vec<u8>)> {
        let s = self.s;
        let mut names = Vec::new();
        let mut prefix = Vec::new();
        let (mut full, mut short) = (Vec::new(), Vec::new());
        let (mut has_alias, mut is_other) = (false, false);
        for i in start + 1..=end {
            if self.is_name(Some(i)) {
                short.clear();
                short.extend_from_slice(&s.at(i).value);
                if !has_alias {
                    full.extend_from_slice(&short);
                }
            } else if s.is_punct(Some(i), b"\\") {
                full.push(b'\\');
            } else if s.is_keyword(Some(i), b"as") {
                has_alias = true;
            } else if s.is_any_keyword(Some(i), &[b"function", b"const"]) {
                is_other = true;
            } else if s.is_punct(Some(i), b"{") {
                prefix = std::mem::take(&mut full);
                short.clear();
            } else if i == end || s.is_any_punct(Some(i), &[b",", b"}"]) {
                let name = [prefix.as_slice(), &std::mem::take(&mut full)].concat();
                let name = name.strip_prefix(b"\\").unwrap_or(&name).to_vec();
                let short = std::mem::take(&mut short);
                if !short.is_empty() && !is_other {
                    names.push((name, short));
                }
                (has_alias, is_other) = (false, false);
            }
        }
        names
    }
}

/// The tokens of a class name.
pub fn name_tokens(name: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::new();
    for (at, part) in name.split(|&c| c == b'\\').enumerate() {
        if at > 0 {
            tokens.push(Token::new(Kind::Punct, b"\\"));
        }
        if !part.is_empty() {
            tokens.push(Token::new(Kind::Ident, part));
        }
    }
    tokens
}

/// The index of the matching delimiter for each bracket, brace and "#[".
fn pairs(s: &Stream) -> Vec<Option<usize>> {
    let mut pairs = vec![None; s.len()];
    let mut open = Vec::new();
    for i in 0..s.len() {
        let t = s.at(i);
        let is_punct = t.kind == Kind::Punct;
        match t.value.as_slice() {
            _ if t.kind == Kind::AttributeStart => open.push(i),
            b"(" | b"[" | b"{" if is_punct => open.push(i),
            _ if t.kind != Kind::AttributeEnd
                && !(is_punct && matches!(t.value.as_slice(), b")" | b"]" | b"}")) => {}
            _ => {
                if let Some(start) = open.pop() {
                    pairs[start] = Some(i);
                    pairs[i] = Some(start);
                }
            }
        }
    }
    pairs
}

fn is_name(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    if t.kind != Kind::Ident {
        return false;
    }
    let next = s.next_meaningful(i);
    if next.is_some_and(|next| s.is_named_argument_colon(next)) {
        return false;
    }
    let is_special = matches!(
        t.value.to_ascii_lowercase().as_slice(),
        b"__class__"
            | b"__dir__"
            | b"__file__"
            | b"__function__"
            | b"__line__"
            | b"__method__"
            | b"__namespace__"
            | b"__trait__"
            | b"__property__"
            | b"exit"
            | b"die"
            | b"eval"
            | b"__halt_compiler"
            | b"namespace"
    );
    let casts = t.names_cast_type() || t.value.eq_ignore_ascii_case(b"void");
    if !is_special && !casts {
        return true;
    }
    let prev = s.prev_meaningful(i);
    if is_special {
        return if t.value.eq_ignore_ascii_case(b"namespace") {
            s.is_punct(prev, b"\\") || !s.is_punct(next, b"\\")
        } else {
            s.is_any_punct(prev, &[b"->", b"?->", b"::", b"\\"])
                || s.is_any_keyword(prev, &[b"function", b"const"])
                || s.is_punct(next, b"\\")
        };
    }
    // "(int)" is one token in PHP
    let is_blank = |j: usize| {
        s.kind(j) == Kind::Whitespace && s.at(j).value.iter().all(|c| matches!(c, b' ' | b'\t'))
    };
    let skip = |j: Option<usize>, step: fn(usize) -> Option<usize>| match j {
        Some(j) if j < s.len() && is_blank(j) => step(j),
        _ => j,
    };
    let before = skip(i.checked_sub(1), |j| j.checked_sub(1));
    let after = skip(Some(i + 1), |j| Some(j + 1)).filter(|&j| j < s.len());
    !(s.is_punct(before, b"(") && s.is_punct(after, b")"))
}
