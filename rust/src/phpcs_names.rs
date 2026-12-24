//! The names in a file and what they refer to, as Slevomat sees them. Port of
//! blink's `slevomat_referenced_names.go`.

use crate::lexer::lex;
use crate::phpcs_file::PhpcsFile;
use crate::token::{Kind, split_binary_prefix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameKind {
    Class,
    Function,
    Constant,
}

impl NameKind {
    /// Constants are case-sensitive.
    pub fn is_same(self, a: &[u8], b: &[u8]) -> bool {
        match self {
            NameKind::Constant => a == b,
            _ => a.eq_ignore_ascii_case(b),
        }
    }
}

/// A name that refers to a class, function or constant.
pub struct Reference {
    /// The name is the text of a string, the tokens are not.
    pub in_string: bool,
    pub name: Vec<u8>,
    /// The tokens to change it in: the name, or the attribute that it is in.
    pub start: usize,
    pub end: usize,
    pub kind: NameKind,
}

pub fn without_root(name: &[u8]) -> &[u8] {
    let start = name.iter().position(|&c| c != b'\\');
    &name[start.unwrap_or(name.len())..]
}

pub fn has_namespace(name: &[u8]) -> bool {
    without_root(name).contains(&b'\\')
}

pub fn last_part(name: &[u8]) -> &[u8] {
    name.rsplit(|&c| c == b'\\').next().unwrap_or(name)
}

/// The text of the tokens, with spaces for their tabs.
pub fn content(f: &PhpcsFile, start: usize, end: usize) -> Vec<u8> {
    (start..=end).flat_map(|i| f.content(i)).copied().collect()
}

/// The first "<?php".
pub fn first_open_tag(f: &PhpcsFile) -> Option<usize> {
    f.next(0, |i| {
        f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=")
    })
}

/// The token at i is a name: no keyword, "self" or "true".
pub fn is_name(f: &PhpcsFile, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"true",
        b"false",
        b"null",
        b"exit",
        b"die",
        b"eval",
        b"__halt_compiler",
        b"self",
        b"parent",
        b"__line__",
        b"__file__",
        b"__dir__",
        b"__function__",
        b"__class__",
        b"__trait__",
        b"__method__",
        b"__namespace__",
        b"__property__",
    ];
    if i >= f.len() || f.kind(i) != Kind::Ident {
        return false;
    }
    let name = f.orig(i).to_ascii_lowercase();
    if let Some(name) = name.strip_prefix(b"\\") {
        return !WORDS[..5].contains(&name);
    }
    if !WORDS.contains(&name.as_slice()) {
        return true;
    }
    let prev = f.prev_effective(i);
    f.is_member_access(prev)
        || f.is_any_keyword(prev, &[b"function", b"const"])
        || (WORDS[..3].contains(&name.as_slice())
            && f.is_any(f.next_effective(i + 1), &[b"(", b"::"]))
}

/// The keyword at i starts a class, interface, trait or enum with a name.
pub fn is_class_keyword(f: &PhpcsFile, i: usize) -> bool {
    f.is_class_like(i) && !f.is_keyword(f.prev_effective(i), b"new")
}

fn is_variable(f: &PhpcsFile, i: impl Into<Option<usize>>) -> bool {
    i.into()
        .is_some_and(|i| i < f.len() && f.kind(i) == Kind::Variable && f.orig(i) != b"$")
}

fn is_modifier(f: &PhpcsFile, i: usize) -> bool {
    let starts = |word: &&[u8]| {
        f.orig(i)
            .get(..word.len())
            .is_some_and(|v| v.eq_ignore_ascii_case(word))
    };
    f.kind(i) == Kind::Keyword
        && [&b"public"[..], b"protected", b"private"]
            .iter()
            .any(starts)
}

/// The "(" of the parameters of the function at i.
pub fn function_paren(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut next = f.next_effective(i + 1)?;
    if f.is(next, b"&") {
        next = f.next_effective(next + 1)?;
    }
    if f.is_keyword(i, b"function") && matches!(f.kind(next), Kind::Ident | Kind::Keyword) {
        next = f.next_effective(next + 1)?;
    }
    Some(next).filter(|&open| f.is(open, b"(") && f.closer(open).is_some())
}

/// The variable at i declares a property, but for promoted ones.
pub fn is_property(f: &PhpcsFile, i: usize) -> bool {
    let is_type = |j: usize| {
        f.kind(j) == Kind::Ident
            || f.is_any_keyword(j, &[b"array", b"callable", b"self", b"parent"])
            || f.is_any(j, &[b"?", b"|", b"&", b"(", b")"])
    };
    let Some(mut before) = f.prev(i, |j| !f.is_empty(j) && !is_type(j)) else {
        return false;
    };
    if f.is_any_keyword(before, &[b"final", b"abstract"]) {
        return true;
    }
    if f.is_keyword(before, b"static") {
        let Some(prev) = f.prev_effective(before) else {
            return false;
        };
        before = prev;
    }
    if f.is_any_keyword(before, &[b"public", b"protected", b"private", b"readonly"]) {
        if f.outer_paren(before).is_none() {
            return true;
        }
        let Some(function) = f.prev(before, |j| f.is_keyword(j, b"function")) else {
            return true;
        };
        let close = function_paren(f, function).and_then(|open| f.closer(open));
        return close.is_some_and(|close| close < before);
    }
    let Some(open) = f.around(i).find(|&open| f.is(open, b"{")) else {
        return false;
    };
    if !f
        .brace_owner(open)
        .is_some_and(|owner| f.is_class_like(owner))
    {
        return false;
    }
    let before = f.prev(i, |j| {
        j == open || f.is_any_keyword(j, &[b"function", b"fn"]) || f.is_any(j, &[b";", b"{", b"}"])
    });
    before.is_some_and(|j| f.kind(j) != Kind::Keyword)
}

/// What PHP_CodeSniffer tells apart and our tokens do not.
pub struct Names<'a> {
    f: &'a PhpcsFile,
    /// The "|", "&" and parentheses of types.
    type_operators: Vec<bool>,
    /// The "?" of types.
    nullables: Vec<bool>,
    /// The ":" of ternaries.
    inline_elses: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum TypePlace {
    Parameter,
    Return,
    Constant,
}

impl<'a> Names<'a> {
    pub fn new(f: &'a PhpcsFile) -> Self {
        let mut names = Names {
            f,
            type_operators: vec![false; f.len()],
            nullables: vec![false; f.len()],
            inline_elses: vec![false; f.len()],
        };
        for i in 0..f.len() {
            names.nullables[i] = f.is(i, b"?") && names.is_nullable(i);
        }
        names.mark_inline_elses();
        names.mark_type_operators();
        names
    }

    /// ReferencedNameHelper::getAllReferencedNames.
    pub fn references(&self, open_tag: usize) -> Vec<Reference> {
        let f = self.f;
        let mut out = Vec::new();
        let mut begin = open_tag + 1;
        while let Some(at) = f.next(begin, |i| self.is_name(i) || self.is_parsed_string(i)) {
            if self.is_parsed_string(at) {
                let end = f.next(at, |i| !self.is_parsed_string(i)).unwrap_or(f.len());
                let names = names_in_string(&content(f, at, end - 1));
                out.extend(names.into_iter().map(|name| Reference {
                    in_string: true,
                    name,
                    start: at,
                    end: at,
                    kind: NameKind::Class,
                }));
                begin = end;
                continue;
            }
            let attribute = (begin..at)
                .rev()
                .find(|&i| f.kind(i) == Kind::AttributeStart)
                .and_then(|open| f.closer(open));
            if let Some(close) = attribute.filter(|&close| close > at) {
                begin = close + 1;
                continue;
            }
            if !self.is_reference(at) {
                let is_part = |i| f.is_empty(i) || self.is_name(i) || self.is_parsed_string(i);
                begin = f.next(at + 1, |i| !is_part(i)).unwrap_or(f.len());
                continue;
            }
            out.push(self.reference(at, at, at, self.kind_of(at)));
            begin = at + 1;
        }
        out
    }

    /// ReferencedNameHelper::getAllReferencedNamesInAttributes.
    pub fn attribute_references(&self, open_tag: usize) -> Vec<Reference> {
        let f = self.f;
        let mut out = Vec::new();
        for open in open_tag + 1..f.len() {
            let Some(close) = f
                .closer(open)
                .filter(|_| f.kind(open) == Kind::AttributeStart)
            else {
                continue;
            };
            let mut level = 0;
            for i in open + 1..close {
                if f.is(i, b"(") {
                    level += 1;
                } else if f.is(i, b")") {
                    level -= 1;
                }
                if !self.is_name(i) {
                    continue;
                }
                let prev = f.prev_effective(i);
                let is_attribute = prev == Some(open) || (level == 0 && f.is(prev, b","));
                if is_attribute {
                    out.push(self.reference(i, open, close, NameKind::Class));
                } else if self.is_reference(i) {
                    out.push(self.reference(i, open, close, self.kind_of(i)));
                }
            }
        }
        out
    }

    fn reference(&self, i: usize, start: usize, end: usize, kind: NameKind) -> Reference {
        Reference {
            in_string: false,
            name: self.f.content(i).to_vec(),
            start,
            end,
            kind,
        }
    }

    /// Also an "array" that is a type, and the "function" of an import.
    fn is_name(&self, i: usize) -> bool {
        let f = self.f;
        match f.kind(i) {
            Kind::Keyword if f.is_keyword(i, b"array") => {
                let next = f.next_effective(i + 1);
                next.is_some() && !f.is(next, b"(")
            }
            Kind::Keyword => {
                f.is_any_keyword(i, &[b"function", b"const"])
                    && f.is_keyword(f.prev_effective(i), b"use")
            }
            Kind::Ident => is_name(f, i) && !self.is_argument_name(i) && !self.is_goto_label(i),
            _ => false,
        }
    }

    fn is_plain(&self, i: usize) -> bool {
        self.f.kind(i) == Kind::Ident && !self.f.orig(i).contains(&b'\\')
    }

    fn is_argument_name(&self, i: impl Into<Option<usize>>) -> bool {
        i.into()
            .is_some_and(|i| self.is_plain(i) && self.f.is_argument_name(i))
    }

    fn is_goto_label(&self, i: usize) -> bool {
        let f = self.f;
        if !self.is_plain(i)
            || self.is_argument_name(i)
            || (i > 0 && f.is(i - 1, b"::"))
            || !f.is(f.next_effective(i + 1), b":")
        {
            return false;
        }
        for j in (1..i).rev() {
            if f.is(j, b"::")
                || f.is_any_keyword(j, &[b"case", b"enum"])
                || (f.is(j, b"?") && !self.nullables[j])
            {
                return false;
            }
            if f.is_any(j, &[b";", b"{"]) || f.kind(j) == Kind::OpenTag {
                return true;
            }
        }
        true
    }

    fn is_goto_colon(&self, i: usize) -> bool {
        self.f
            .prev_effective(i)
            .is_some_and(|prev| self.is_goto_label(prev))
    }

    /// A string or heredoc that can have variables.
    fn is_parsed_string(&self, i: usize) -> bool {
        let f = self.f;
        if f.kind(i) != Kind::String {
            return false;
        }
        if !f.toks[i].heredoc {
            let goes_on = |j: usize| {
                f.kind(j) == Kind::String && !f.toks[j].heredoc && f.orig(j).ends_with(b"\n")
            };
            let start = (0..i).rev().take_while(|&j| goes_on(j)).last();
            let (_, text) = split_binary_prefix(f.orig(start.unwrap_or(i)));
            return text.starts_with(b"\"");
        }
        let opens = |j: usize| split_binary_prefix(f.orig(j)).1.starts_with(b"<<<");
        if opens(i) || !f.orig(i).ends_with(b"\n") {
            return false;
        }
        let start = f.prev(i, opens).unwrap_or(0);
        let mark = split_binary_prefix(f.orig(start)).1.strip_prefix(b"<<<");
        !mark.is_some_and(|mark| mark.trim_ascii_start().starts_with(b"'"))
    }

    /// The "const" of a declaration, not of an import.
    pub fn is_const(&self, i: impl Into<Option<usize>>) -> bool {
        i.into().is_some_and(|i| {
            self.f.is_keyword(i, b"const") && !self.f.is_keyword(self.f.prev_effective(i), b"use")
        })
    }

    /// The "function" of a declaration with a name, not of an import.
    pub fn is_function(&self, i: impl Into<Option<usize>>) -> bool {
        i.into().is_some_and(|i| {
            let f = self.f;
            f.is_keyword(i, b"function")
                && !f.is_keyword(f.prev_effective(i), b"use")
                && !f.is_closure(i)
        })
    }

    /// ReferencedNameHelper::getReferenceType.
    fn kind_of(&self, i: usize) -> NameKind {
        let f = self.f;
        let next = f.next_effective(i + 1);
        let prev = f.prev_effective(i);
        let is_operator =
            |i: Option<usize>, v: &[u8]| f.is(i, v) && !i.is_some_and(|i| self.type_operators[i]);
        let joins_types = |i: Option<usize>| {
            f.is_any(i, &[b"|", b"&"]) && i.is_some_and(|i| self.type_operators[i])
        };
        let starts_parameter = |i: Option<usize>| is_variable(f, i) || f.is(i, b"...");
        if is_operator(next, b"(") {
            return if f.is_keyword(prev, b"new") {
                NameKind::Class
            } else {
                NameKind::Function
            };
        }
        if self.is_const(prev) || joins_types(prev) || joins_types(next) {
            return NameKind::Class;
        }
        if let Some(next) = next.filter(|&next| f.is(next, b"&")) {
            return if starts_parameter(f.next_effective(next + 1)) {
                NameKind::Class
            } else {
                NameKind::Constant
            };
        }
        if starts_parameter(next) {
            return NameKind::Class;
        }
        if let Some(prev) = prev
            && f.is(prev, b":")
            && !self.inline_elses[prev]
            && !self.is_goto_colon(prev)
        {
            let is_argument = self.is_argument_name(f.prev_effective(prev));
            return if is_argument && !f.is(next, b"::") {
                NameKind::Constant
            } else {
                NameKind::Class
            };
        }
        const BEFORE_CLASS: &[&[u8]] = &[b"extends", b"implements", b"instanceof", b"use", b"new"];
        if f.is_any_keyword(prev, BEFORE_CLASS)
            || prev.is_some_and(|prev| self.nullables[prev])
            || f.is(next, b"::")
        {
            return NameKind::Class;
        }
        let prev = prev.unwrap_or(0);
        if f.is(prev, b",") {
            let before = f.prev(prev, |j| {
                !f.is(j, b",") && !self.is_name(j) && !f.is_empty(j)
            });
            return if f.is_any_keyword(before, &[b"implements", b"extends", b"use"]) {
                NameKind::Class
            } else {
                NameKind::Constant
            };
        }
        let joins_caught = |i: usize| is_operator(Some(i), b"|") || is_operator(Some(i), b"(");
        if joins_caught(prev) {
            let before = f.prev(prev, |j| {
                !joins_caught(j) && !self.is_name(j) && !f.is_empty(j)
            });
            if f.is_keyword(before, b"catch") {
                return NameKind::Class;
            }
        }
        NameKind::Constant
    }

    /// ReferencedNameHelper::isReferencedName.
    fn is_reference(&self, i: usize) -> bool {
        const TYPES: &[&[u8]] = &[
            b"int",
            b"integer",
            b"false",
            b"float",
            b"string",
            b"bool",
            b"boolean",
            b"callable",
            b"self",
            b"array",
            b"iterable",
            b"void",
            b"never",
            b"object",
        ];
        let f = self.f;
        if self.is_property_hook(i) {
            return false;
        }
        let next = f.next_effective(i + 1);
        let prev = f.prev_effective(i);
        if f.is(next, b"::") {
            return !f.is_any(prev, &[b"->", b"?->"]);
        }
        let condition = f
            .around(i)
            .filter(|&open| f.is(open, b"{"))
            .find_map(|open| f.scope_condition(open));
        if f.is_keyword(condition, b"use") {
            return false;
        }
        if f.is(next, b"=") {
            let is_type = |j: usize| {
                f.is_empty(j)
                    || f.kind(j) == Kind::Ident
                    || f.is_keyword(j, b"callable")
                    || self.is_name(j)
                    || self.type_operators[j]
                    || self.nullables[j]
            };
            if self.is_const(f.prev(i, |j| !is_type(j))) {
                return false;
            }
        }
        if f.is_keyword(prev, b"use") {
            let class = f.prev(i, |j| f.is_any_keyword(j, &[b"class", b"trait", b"enum"]));
            let close = class.and_then(|class| f.scope_closer(class));
            return close
                .is_some_and(|close| i < close && f.partner(close).is_some_and(|open| open < i));
        }
        if let Some(prev) = prev {
            if f.is(prev, b"(") && f.is_keyword(f.prev_effective(prev), b"declare") {
                return false;
            }
            let is_declare = |j: usize| f.is_keyword(j, b"declare");
            if f.is(prev, b",") {
                if self.prev_in_statement(prev, is_declare).is_some() {
                    return false;
                }
                let constant = self.prev_in_statement(prev, |j| self.is_const(j));
                let starts_array = |j: usize| f.is_short_array(j) || f.is_keyword(j, b"array");
                if constant.is_some_and(|constant| !(constant + 1..i).any(starts_array)) {
                    return false;
                }
            }
            if f.is(prev, b"&")
                && !self.type_operators[prev]
                && !is_variable(f, f.prev_effective(prev))
                && self
                    .prev_in_statement(prev, |j| self.is_function(j))
                    .is_some()
            {
                return false;
            }
            let is_enum_case = || {
                let owner = f.bodies(prev).next().and_then(|open| f.brace_owner(open));
                f.is_keyword(prev, b"case") && f.is_keyword(owner, b"enum")
            };
            if f.is_any_keyword(prev, &[b"goto", b"namespace"])
                || self.is_function(prev)
                || f.is_member_access(prev)
                || is_enum_case()
                || is_class_keyword(f, prev)
                || (f.is_keyword(prev, b"as") && f.outer_paren(prev).is_none())
            {
                return false;
            }
        }
        !TYPES.contains(&f.content(i)) || f.is(next, b"(")
    }

    fn prev_in_statement(&self, end: usize, matches: impl Fn(usize) -> bool) -> Option<usize> {
        let f = self.f;
        let mut i = end;
        while i > 0 {
            i -= 1;
            if matches(i) {
                return Some(i);
            }
            if f.is_any(i, &[b")", b"]", b"}"]) {
                i = f.partner(i).unwrap_or(i);
            } else if f.is(i, b";") {
                return None;
            }
        }
        None
    }

    /// The "get" or "set" of a property hook.
    fn is_property_hook(&self, i: usize) -> bool {
        let f = self.f;
        let name = f.content(i);
        if !name.eq_ignore_ascii_case(b"get") && !name.eq_ignore_ascii_case(b"set") {
            return false;
        }
        let next = f.next_effective(i + 1);
        if !f.is_any(next, &[b"=>", b"{", b"(", b";"]) {
            return false;
        }
        let holds = |j: usize| f.is(j, b"{") && f.closer(j).is_some_and(|close| close >= i);
        let Some(open) = f.prev(i, holds) else {
            return false;
        };
        if f.scope_condition(open).is_some() {
            return false;
        }
        let Some(variable) = f.prev(open, |j| is_variable(f, j)) else {
            return false;
        };
        let after = f.next_effective(variable + 1);
        if after != Some(open) {
            let end = after
                .filter(|&after| f.is(after, b"="))
                .and_then(|after| f.next(after + 1, |j| f.is_any(j, &[b";", b"{", b"}"])));
            if end != Some(open)
                || (!is_property(f, variable) && !self.is_promoted_property(variable))
            {
                return false;
            }
        }
        let mut prev = f.prev_effective(i);
        while let Some(p) = prev {
            if f.kind(p) == Kind::AttributeEnd
                && let Some(start) = f.partner(p)
            {
                prev = f.prev_effective(start);
            } else if f.is_keyword(p, b"final") || f.is(p, b"&") {
                prev = f.prev_effective(p);
            } else {
                break;
            }
        }
        prev == Some(open) || f.is_any(prev, &[b";", b"}"])
    }

    fn is_promoted_property(&self, variable: usize) -> bool {
        let f = self.f;
        let is_type = |j: usize| {
            f.kind(j) == Kind::Ident
                || f.is_any_keyword(j, &[b"array", b"callable", b"self", b"parent"])
                || f.is_any(j, &[b"?", b"|", b"&", b"(", b")", b"..."])
        };
        let before = f.prev(variable, |j| !f.is_empty(j) && !is_type(j));
        let is_modified = before
            .is_some_and(|j| is_modifier(f, j) || f.is_any_keyword(j, &[b"readonly", b"final"]));
        let owner = f
            .outer_paren(variable)
            .and_then(|open| self.paren_owner(open));
        is_modified && f.is_keyword(owner, b"function")
    }

    /// PHP_CodeSniffer's choice between T_NULLABLE and T_INLINE_THEN.
    fn is_nullable(&self, i: usize) -> bool {
        let f = self.f;
        if self.is_const(f.prev_effective(i)) {
            return true;
        }
        let is_part = |j: usize| {
            f.kind(j) == Kind::Ident
                || f.is_any_keyword(j, &[b"namespace", b"array"])
                || f.is(j, b"\\")
        };
        let Some(after) = f.next(i + 1, |j| !f.is_empty(j) && !is_part(j)) else {
            return false;
        };
        let last = f.prev(after, is_part).filter(|&last| last > i);
        let is_call = match last {
            None => !f.is_keyword(after, b"callable"),
            Some(last) if f.is_keyword(last, b"array") => f.is(after, b"("),
            Some(_) => f.is_any(after, &[b"::", b"(", b":"]),
        };
        if is_call {
            return false;
        }
        let mut is_first = true;
        let mut last_seen = None;
        for j in (0..i).rev() {
            if f.is_keyword(j, b"static") && f.is_any(last_seen, &[b"::", b"("]) {
                last_seen = Some(j);
                continue;
            }
            if f.is_empty(j) {
                continue;
            }
            if is_first && (f.is_any(j, &[b":", b","]) || f.kind(j) == Kind::AttributeEnd) {
                return true;
            }
            is_first = false;
            const BEFORE_TYPE: &[&[u8]] = &[
                b"function",
                b"fn",
                b"abstract",
                b"final",
                b"static",
                b"var",
                b"readonly",
            ];
            if f.is_any_keyword(j, BEFORE_TYPE) || is_modifier(f, j) {
                return true;
            }
            if f.is_any(j, &[b"=>", b"=", b"{", b";"]) || f.kind(j) == Kind::OpenTag {
                return false;
            }
            last_seen = Some(j);
        }
        false
    }

    /// Finds the ":" that PHP_CodeSniffer makes a T_INLINE_ELSE.
    fn mark_inline_elses(&mut self) {
        let f = self.f;
        let mut ternaries = Vec::new();
        for i in 0..f.len() {
            if f.is(i, b"?") && !self.nullables[i] {
                ternaries.push(i);
            }
            let Some(&then) = ternaries.last().filter(|_| f.is(i, b":")) else {
                continue;
            };
            let prev = f.prev_effective(i);
            if self.is_goto_colon(i) || self.is_argument_name(prev) {
                continue;
            }
            let open = prev.filter(|&p| f.is(p, b")")).and_then(|p| f.partner(p));
            if let Some(open) = open {
                let owner = f.prev(open, |j| !f.is_empty(j) && !self.is_plain(j));
                if f.is_any_keyword(owner, &[b"function", b"fn", b"use"]) {
                    continue;
                }
            }
            let is_end = |j: usize| f.is_any(j, &[b";", b"{", b"}"]);
            let is_case = |j: usize| f.is_any_keyword(j, &[b"case", b"default"]);
            let before = (then + 1..=i).rev().find(|&j| is_case(j) || is_end(j));
            if !before.is_some_and(is_case) {
                ternaries.pop();
                self.inline_elses[i] = true;
            }
        }
    }

    /// The keyword that PHP_CodeSniffer gives a "(".
    fn paren_owner(&self, open: usize) -> Option<usize> {
        const OWNERS: &[&[u8]] = &[
            b"array",
            b"list",
            b"function",
            b"use",
            b"class",
            b"while",
            b"for",
            b"foreach",
            b"switch",
            b"if",
            b"elseif",
            b"catch",
            b"declare",
            b"match",
            b"isset",
            b"empty",
            b"unset",
        ];
        let f = self.f;
        let before = f.prev_effective(open)?;
        if f.kind(before) == Kind::Keyword {
            return Some(before).filter(|&before| f.is_any_keyword(before, OWNERS));
        }
        if f.kind(before) != Kind::Ident {
            return None;
        }
        let mut function = f.prev_effective(before);
        if let Some(amp) = function.filter(|&j| f.is(j, b"&")) {
            function = f.prev_effective(amp);
        }
        if f.is_keyword(function, b"function") {
            return function;
        }
        let name = f.orig(before).to_ascii_lowercase();
        matches!(name.as_slice(), b"exit" | b"die" | b"eval").then_some(before)
    }

    /// Finds the operators of types, like the PHP tokenizer of PHP_CodeSniffer.
    fn mark_type_operators(&mut self) {
        let mut last_seen = self.f.len();
        for i in (0..self.f.len()).rev() {
            if !self.f.is_any(i, &[b"|", b"&", b")"]) || self.type_operators[i] || last_seen < i {
                continue;
            }
            if let Some(operators) = self.type_operators_at(i, &mut last_seen) {
                for operator in operators {
                    self.type_operators[operator] = true;
                }
            }
        }
    }

    fn type_operators_at(&self, i: usize, last_seen: &mut usize) -> Option<Vec<usize>> {
        let f = self.f;
        let closes_group = f.is(i, b")")
            && f.partner(i)
                .is_none_or(|open| self.paren_owner(open).is_none());
        let mut is_followed = closes_group;
        let mut after = None;
        for j in (i + 1..f.len()).filter(|&j| !f.is_empty(j)) {
            if self.is_type(j, true) {
                is_followed = true;
            } else if !is_followed
                || !(f.is(j, b"...") || (f.is(j, b"&") && !self.type_operators[j]))
            {
                after = Some(j);
                break;
            }
        }
        let after = after.filter(|_| is_followed)?;
        let opens_function = || {
            let owner = f.brace_owner(after);
            f.is(after, b"{") && f.is_keyword(owner, b"function")
        };
        let place = if is_variable(f, after) {
            TypePlace::Parameter
        } else if f.is_any(after, &[b"=>", b";"]) || opens_function() {
            TypePlace::Return
        } else if f.is(after, b"=") {
            TypePlace::Constant
        } else {
            return None;
        };
        let mut operators = vec![i];
        let mut parens = usize::from(f.is(i, b")"));
        let mut has_type = false;
        let mut before = None;
        for j in (0..i).rev().filter(|&j| !f.is_empty(j)) {
            if place == TypePlace::Parameter && f.is(j, b"(") && self.opens_parameters(j) {
                before = Some(j);
                break;
            }
            if self.is_type(j, place != TypePlace::Parameter) {
                has_type = true;
            } else if f.is_any(j, &[b"|", b"&"]) {
                operators.push(j);
            } else if f.is_any(j, &[b"(", b")"]) {
                parens += 1;
                operators.push(j);
            } else if !has_type || !f.is(j, b"?") {
                before = Some(j);
                break;
            }
        }
        let mut is_type = false;
        if let Some(before) = before {
            if place == TypePlace::Return && f.is(before, b":") {
                let close = f.prev_effective(before).filter(|&j| f.is(j, b")"))?;
                let open = f.partner(close);
                let owner = open.and_then(|open| self.paren_owner(open));
                is_type = f.is_any_keyword(owner, &[b"function", b"use"])
                    || (owner.is_none()
                        && open.is_some_and(|open| f.is_keyword(f.prev_effective(open), b"fn")));
            } else {
                is_type = match place {
                    TypePlace::Return => false,
                    TypePlace::Constant => self.is_const(before),
                    TypePlace::Parameter => {
                        const MODIFIERS: &[&[u8]] =
                            &[b"var", b"static", b"readonly", b"final", b"abstract"];
                        f.is(before, b"(")
                            || is_modifier(f, before)
                            || f.is_any_keyword(before, MODIFIERS)
                    }
                };
            }
        }
        *last_seen = before.unwrap_or(0);
        if !is_type && place == TypePlace::Parameter {
            let open = f.outer_paren(i);
            is_type = open.is_some_and(|open| self.opens_parameters(open));
        }
        (is_type && parens % 2 == 0).then_some(operators)
    }

    /// The "(" belongs to a function or arrow function.
    fn opens_parameters(&self, open: usize) -> bool {
        let f = self.f;
        if f.is_keyword(self.paren_owner(open), b"function") {
            return true;
        }
        let before = f.prev(open, |j| !f.is_empty(j) && !f.is(j, b"&"));
        f.is_keyword(before, b"fn")
    }

    fn is_type(&self, i: usize, with_static: bool) -> bool {
        let f = self.f;
        match f.kind(i) {
            Kind::Ident => true,
            Kind::Keyword if f.is_keyword(i, b"static") => with_static,
            Kind::Keyword => {
                f.is_keyword(i, b"callable") || (f.is_keyword(i, b"array") && self.is_name(i))
            }
            _ => false,
        }
    }
}

impl Names<'_> {
    /// The "|", "&" or parenthesis of a type.
    pub fn is_type_operator(&self, i: usize) -> bool {
        self.type_operators[i]
    }

    /// The "?" of a type, PHP_CodeSniffer's T_NULLABLE.
    pub fn is_nullable_mark(&self, i: usize) -> bool {
        self.nullables[i]
    }

    pub fn is_name_token(&self, i: usize) -> bool {
        self.is_name(i)
    }
}

/// ReferencedNameHelper::getReferencedNamesFromString.
fn names_in_string(v: &[u8]) -> Vec<Vec<u8>> {
    let tokens = lex(&[b"<?php ", v].concat());
    let is_part = |i: &usize| {
        tokens
            .get(*i)
            .is_some_and(|t| t.kind == Kind::Ident || t.is(Kind::Punct, b"\\"))
    };
    let join = |range: std::ops::Range<usize>| -> Vec<u8> {
        tokens[range]
            .iter()
            .flat_map(|t| t.value.to_vec())
            .collect()
    };
    let mut names = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.is(Kind::Punct, b"::") {
            let start = (0..i).rev().take_while(is_part).last();
            names.push(join(start.unwrap_or(i)..i));
        } else if t.kind == Kind::Keyword && t.value.eq_ignore_ascii_case(b"new") {
            let is_space = |i: &usize| tokens.get(*i).is_some_and(|t| t.kind == Kind::Whitespace);
            let start = i + 1 + (i + 1..).take_while(is_space).count();
            names.push(join(start..start + (start..).take_while(is_part).count()));
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

/// The "namespace" keywords that start a namespace.
pub fn namespaces(f: &PhpcsFile) -> Vec<usize> {
    let starts =
        |&i: &usize| f.is_keyword(i, b"namespace") && !f.is(f.next_effective(i + 1), b"\\");
    (0..f.len()).filter(starts).collect()
}

pub struct Import {
    /// The "use".
    pub at: usize,
    pub kind: NameKind,
    /// Without the first "\".
    pub full_name: Vec<u8>,
    /// What the file calls it.
    pub name: Vec<u8>,
}

/// The imports behind an open tag or "namespace".
pub struct ImportGroup {
    pub anchor: usize,
    pub imports: Vec<Import>,
}

pub struct Imports<'a> {
    f: &'a PhpcsFile,
    pub groups: Vec<ImportGroup>,
}

impl<'a> Imports<'a> {
    /// UseStatementHelper::getFileUseStatements. When a name is imported twice,
    /// the later import takes the place of the first.
    pub fn new(f: &'a PhpcsFile) -> Self {
        let mut groups: Vec<ImportGroup> = Vec::new();
        let is_anchor = |i: usize| f.kind(i) == Kind::OpenTag || f.is_keyword(i, b"namespace");
        let first = f.next(0, is_anchor);
        let mut i = first.unwrap_or(f.len());
        let mut anchor = i;
        while i + 1 < f.len() {
            i += 1;
            if is_class_keyword(f, i) {
                i = f.scope_closer(i).filter(|&end| end > i).unwrap_or(i);
                continue;
            }
            if !f.is_keyword(i, b"use") || is_group_import(f, i) || !is_import(f, i) {
                continue;
            }
            anchor = (anchor..i).rev().find(|&j| is_anchor(j)).unwrap_or(anchor);
            let import = import_at(f, i);
            let at = groups.iter().position(|group| group.anchor == anchor);
            let at = at.unwrap_or_else(|| {
                groups.push(ImportGroup {
                    anchor,
                    imports: Vec::new(),
                });
                groups.len() - 1
            });
            let imports = &mut groups[at].imports;
            let same = imports.iter_mut().find(|other| {
                other.kind == import.kind && import.kind.is_same(&other.name, &import.name)
            });
            match same {
                Some(other) => *other = import,
                None => imports.push(import),
            }
        }
        Imports { f, groups }
    }

    /// The imports that the token at i can use.
    pub fn at(&self, i: usize) -> &[Import] {
        let group = match self.groups.as_slice() {
            [group] => Some(group),
            groups => groups.iter().rfind(|group| group.anchor < i),
        };
        group.map_or(&[], |group| &group.imports)
    }

    pub fn find(&self, i: usize, kind: NameKind, name: &[u8]) -> Option<&Import> {
        self.at(i)
            .iter()
            .find(|import| import.kind == kind && kind.is_same(&import.name, name))
    }

    /// NamespaceHelper::resolveName.
    pub fn resolve(&self, i: usize, kind: NameKind, name: &[u8]) -> Vec<u8> {
        if name.starts_with(b"\\") {
            return name.to_vec();
        }
        let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
        let import = self
            .find(i, kind, name)
            .map(|import| (import, &b""[..]))
            .or_else(|| Some((self.find(i, kind, first)?, &name[first.len()..])));
        if let Some((import, rest)) = import {
            return [b"\\", import.full_name.as_slice(), rest].concat();
        }
        let namespace = namespaces(self.f).into_iter().rfind(|&at| at < i);
        let namespace = namespace.map_or(Vec::new(), |at| namespace_name(self.f, at));
        let separator: &[u8] = if namespace.is_empty() { b"" } else { b"\\" };
        [b"\\", namespace.as_slice(), separator, name].concat()
    }
}

impl Imports<'_> {
    /// NamespaceHelper::resolveClassName: the namespace is the token after the
    /// last "namespace" before i.
    pub fn resolve_class_name(&self, i: usize, name: &[u8]) -> Vec<u8> {
        if name.starts_with(b"\\") {
            return name.to_vec();
        }
        let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
        let import = self
            .find(i, NameKind::Class, name)
            .map(|import| (import, &b""[..]))
            .or_else(|| {
                let rest = &name[first.len()..];
                let import = self.find(i, NameKind::Class, first)?;
                (!rest.is_empty()).then_some((import, rest))
            });
        if let Some((import, rest)) = import {
            return [b"\\", import.full_name.as_slice(), rest].concat();
        }
        let f = self.f;
        let namespace = (0..i).rev().find(|&j| f.is_keyword(j, b"namespace"));
        match namespace.and_then(|at| f.next_effective(at + 1)) {
            Some(n) => [b"\\", f.content(n), b"\\", name].concat(),
            None => [b"\\", name].concat(),
        }
    }
}

pub fn namespace_name(f: &PhpcsFile, at: usize) -> Vec<u8> {
    let name = f.next_effective(at + 1).filter(|&name| is_name(f, name));
    name.map_or(Vec::new(), |name| f.content(name).to_vec())
}

fn opens_import_group(f: &PhpcsFile, i: usize) -> bool {
    f.scopes().codes[i] == "open_use_group"
}

fn is_group_import(f: &PhpcsFile, at: usize) -> bool {
    f.next(at + 1, |i| f.is(i, b";") || opens_import_group(f, i))
        .is_some_and(|i| !f.is(i, b";"))
}

/// UseStatementHelper::isImportUse: the "use" belongs to no closure or class.
fn is_import(f: &PhpcsFile, at: usize) -> bool {
    let Some(next) = f.next_effective(at + 1).filter(|&next| !f.is(next, b"(")) else {
        return false;
    };
    if f.is_any_keyword(next, &[b"function", b"const"]) {
        return true;
    }
    let is_start = |i: usize| {
        f.kind(i) == Kind::OpenTag
            || f.is_any_keyword(i, &[b"declare", b"namespace"])
            || (f.is_any(i, &[b"{", b"}"])
                && !matches!(f.scopes().codes[i], "open_use_group" | "close_use_group"))
    };
    let Some(prev) = f.prev(at, is_start) else {
        return true;
    };
    let opens = f.is(prev, b"{");
    let open = if opens { Some(prev) } else { f.partner(prev) };
    if !f.is_any(prev, &[b"{", b"}"]) || !open.is_some_and(|open| f.opens_body(open)) {
        return true;
    }
    let Some(condition) = f.scope_condition(prev) else {
        return true;
    };
    if (opens && f.is_class_like(condition)) || f.is_keyword(condition, b"use") {
        return false;
    }
    let is_in_class = || {
        let mut owners = f.bodies(at).filter_map(|open| f.brace_owner(open));
        owners.any(|owner| is_class_keyword(f, owner))
    };
    !f.is_keyword(condition, b"function") || f.is_closure(condition) || !is_in_class()
}

fn import_at(f: &PhpcsFile, at: usize) -> Import {
    let kind = match f.next_effective(at + 1).map(|next| f.orig(next)) {
        Some(b"function") => NameKind::Function,
        Some(b"const") => NameKind::Constant,
        _ => NameKind::Class,
    };
    let end = f.next(at + 1, |i| f.is_any(i, &[b";", b","]));
    let end = end.unwrap_or(f.len());
    let alias_at = (at + 1..end).find(|&i| f.is_keyword(i, b"as"));
    let last = f.prev_effective(alias_at.unwrap_or(end));
    let full_name = last.map_or(Vec::new(), |last| without_root(f.content(last)).to_vec());
    let name = match alias_at {
        Some(alias) => f
            .next(alias + 1, |i| f.kind(i) == Kind::Ident)
            .map_or(Vec::new(), |i| f.content(i).to_vec()),
        None => last_part(&full_name).to_vec(),
    };
    Import {
        at,
        kind,
        full_name,
        name,
    }
}
