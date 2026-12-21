//! Calls of global functions, like PHP-CS-Fixer's FunctionsAnalyzer and
//! ArgumentsAnalyzer.

use std::cell::OnceCell;

use crate::stream::Stream;
use crate::token::{Kind, Token, split_binary_prefix};

/// A call "name(...)"; close is None when the "(" has no match.
pub struct Call {
    pub name: usize,
    pub open: usize,
    pub close: Option<usize>,
}

/// The part of the file that belongs to one namespace, its ends included.
pub struct Scope {
    pub start: usize,
    pub end: usize,
    pub is_global: bool,
}

/// "use [function] Full\Name [as Short];"
pub struct Import {
    pub start: usize,
    pub end: usize,
    pub full: Vec<u8>,
    pub short: Vec<u8>,
    pub is_function: bool,
}

impl Import {
    fn full_without_slash(&self) -> &[u8] {
        let slashes = self.full.iter().take_while(|&&c| c == b'\\').count();
        &self.full[slashes..]
    }

    pub fn is_renamed(&self) -> bool {
        !self.short.eq_ignore_ascii_case(self.full_without_slash())
    }

    pub fn is_in(&self, scope: &Scope) -> bool {
        self.start >= scope.start && self.end <= scope.end
    }
}

/// What the questions about calls need to know of the whole file.
pub struct CallIndex {
    /// The names before a "(", in order
    names: Vec<usize>,
    /// Only files with a call that a rule looks for need these
    scopes: OnceCell<Vec<Scope>>,
    declared: OnceCell<Vec<usize>>,
    imports: OnceCell<Vec<Import>>,
}

impl CallIndex {
    pub fn new(s: &Stream) -> Self {
        let mut names = Vec::new();
        let mut last_name = None;
        for (i, t) in s.tokens().iter().enumerate() {
            if t.is_trivia() {
                continue;
            }
            if let Some(name) = last_name
                && t.is(Kind::Punct, b"(")
            {
                names.push(name);
            }
            last_name = (t.kind == Kind::Ident).then_some(i);
        }
        CallIndex {
            names,
            scopes: OnceCell::new(),
            declared: OnceCell::new(),
            imports: OnceCell::new(),
        }
    }
}

/// The names before a "(" that match, in order. They can name methods too, see
/// is_global_call.
pub fn called(s: &Stream, matches: impl Fn(&[u8]) -> bool) -> Vec<usize> {
    let names = &s.call_index().names;
    let names = names.iter().copied();
    names.filter(|&i| matches(&s.at(i).value)).collect()
}

pub fn called_as(s: &Stream, function: &[u8]) -> Vec<usize> {
    called(s, |name| name.eq_ignore_ascii_case(function))
}

pub fn punct(v: &[u8]) -> Token {
    Token::new(Kind::Punct, v)
}

pub fn ident(v: &[u8]) -> Token {
    Token::new(Kind::Ident, v)
}

pub fn space() -> Token {
    Token::new(Kind::Whitespace, b" ")
}

/// Splits the source again, after edits that leave other tokens than the lexer.
pub fn relex(s: &mut Stream) {
    s.reload(&s.render());
}

/// A T_STRING; PHP has own tokens for magic constants like __DIR__.
pub fn is_name(s: &Stream, i: usize) -> bool {
    const MAGIC: &[&[u8]] = &[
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
    let t = s.at(i);
    t.kind == Kind::Ident && !MAGIC.iter().any(|m| t.value.eq_ignore_ascii_case(m))
}

/// A whole single- or double-quoted string without variables in it.
pub fn is_constant_string(t: &Token) -> bool {
    let (_, v) = split_binary_prefix(&t.value);
    if !t.is_literal() || v.len() < 2 {
        return false;
    }
    match v[0] {
        b'\'' => v.ends_with(b"'"),
        b'"' => v.ends_with(b"\"") && !has_variable(&v[1..v.len() - 1]),
        _ => false,
    }
}

fn has_variable(v: &[u8]) -> bool {
    let mut i = 0;
    while i < v.len() {
        match (v[i], v.get(i + 1)) {
            (b'\\', _) => i += 1,
            (b'{', Some(b'$')) => return true,
            (b'$', Some(&c)) if c == b'{' || c == b'_' || c >= 0x80 || c.is_ascii_alphabetic() => {
                return true;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// The "..." at i spreads, it is not the one of "name(...)".
pub fn is_spread(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"...")
        && !(s.is_punct(s.prev_meaningful(i), b"(") && s.is_punct(s.next_meaningful(i), b")"))
}

/// The end of the block that the token at i opens.
pub fn block_end(s: &Stream, i: usize) -> Option<usize> {
    if s.kind(i) == Kind::AttributeStart {
        return s.attribute_end(i);
    }
    if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
        return s.match_forward(i);
    }
    None
}

/// First and last token of each argument, with the space and comments around it.
pub fn arguments(s: &Stream, open: usize, close: usize) -> Vec<(usize, usize)> {
    let mut arguments = Vec::new();
    let first = s.next_meaningful(open);
    if first.is_none() || s.is_punct(first, b")") {
        return arguments;
    }
    let mut start = open + 1;
    let mut i = open + 1;
    while i < close {
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if s.is_punct(Some(i), b",") {
            if s.next_meaningful(i) == Some(close) {
                break;
            }
            arguments.push((start, i - 1));
            start = i + 1;
        }
        i += 1;
    }
    arguments.push((start, i - 1));
    arguments
}

/// The next call of a global function whose name and "(" are in start..=end.
pub fn find_call(s: &Stream, function: &[u8], start: usize, end: usize) -> Option<Call> {
    let index = s.call_index();
    let from = index.names.partition_point(|&name| name < start);
    for &name in index.names[from..].iter().take_while(|&&name| name < end) {
        if s.at(name).value.eq_ignore_ascii_case(function)
            && let Some(open) = s.next_meaningful(name).filter(|&open| open <= end)
            && is_global_call(s, name)
        {
            return Some(Call {
                name,
                open,
                close: s.match_forward(open),
            });
        }
    }
    None
}

/// The name at i is called as a global function: it is no method, declaration,
/// attribute or "name(...)", and the namespace has no function of that name.
pub fn is_global_call(s: &Stream, i: usize) -> bool {
    let open = s.next_meaningful(i);
    let dots = open.and_then(|open| s.next_meaningful(open));
    let is_callable = dots.is_some_and(|n| s.is_punct(Some(n), b"...") && !is_spread(s, n));
    !is_callable && refers_to_function(s, i)
}

/// Like is_global_call, but also for the name of "name(...)".
pub fn refers_to_function(s: &Stream, i: usize) -> bool {
    let open = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("));
    let Some(open) = open.filter(|_| s.kind(i) == Kind::Ident) else {
        return false;
    };
    let mut before = s.prev_meaningful(i);
    let is_qualified = s.is_punct(before, b"\\");
    if is_qualified {
        before = before.and_then(|slash| s.prev_meaningful(slash));
    }
    if before.is_some_and(|p| excludes_call(s, p)) {
        return false;
    }
    if is_qualified {
        return true;
    }
    if s.at(i).value.eq_ignore_ascii_case(b"set") {
        if !s.is_any_punct(before, &[b"{", b";", b"}"]) {
            return true;
        }
        let after = s.match_forward(open).and_then(|c| s.next_meaningful(c));
        if s.is_any_punct(after, &[b"{", b"=>"]) {
            return false;
        }
    }
    names_global_function(s, i) && !is_attribute(s, i)
}

/// The name at i, without a "\" before it, is of no imported or declared function.
pub fn names_global_function(s: &Stream, i: usize) -> bool {
    let name = s.at(i).value.as_slice();
    let index = s.call_index();
    let scopes = index.scopes.get_or_init(|| scopes(s));
    let current = scopes
        .iter()
        .find(|scope| (scope.start..=scope.end).contains(&i));
    let scope = current.or(scopes.last());
    let (start, end) = scope.map_or((0, s.len() - 1), |scope| (scope.start, scope.end));
    let is_declared =
        |&d: &usize| d >= start && d <= end && s.at(d).value.eq_ignore_ascii_case(name);
    if !current.is_some_and(|scope| scope.is_global)
        && index
            .declared
            .get_or_init(|| declared_functions(s))
            .iter()
            .any(is_declared)
    {
        return false;
    }
    let imports = index.imports.get_or_init(|| imports(s));
    let import = imports.iter().find(|import| {
        import.is_function
            && import.start >= start
            && import.end <= end
            && import.short.eq_ignore_ascii_case(name)
    });
    if let Some(import) = import {
        return import.short == import.full_without_slash();
    }
    true
}

/// After the token at i, a name is something else than a called function.
fn excludes_call(s: &Stream, i: usize) -> bool {
    let at = Some(i);
    match s.kind(i) {
        Kind::Ident => is_name(s, i),
        Kind::AttributeStart => true,
        Kind::Keyword => {
            s.is_any_keyword(at, &[b"function", b"new"]) || is_namespace_operator(s, i)
        }
        Kind::Punct => {
            s.is_any_punct(at, &[b"::", b"->", b"?->"])
                || (s.is_punct(at, b"&") && s.is_keyword(s.prev_meaningful(i), b"function"))
        }
        _ => false,
    }
}

/// "namespace\name"
pub fn is_namespace_operator(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"namespace") && s.is_punct(s.next_meaningful(i), b"\\")
}

pub fn scopes(s: &Stream) -> Vec<Scope> {
    let is_declaration =
        |i: usize| s.is_keyword(Some(i), b"namespace") && !is_namespace_operator(s, i);
    let mut scopes = Vec::new();
    let mut i = 1;
    while i < s.len() {
        if is_declaration(i) {
            let Some(after) = s.next_punct(i, &[b";", b"{"]) else {
                break;
            };
            let end = if s.is_punct(Some(after), b"{") {
                s.match_forward(after).unwrap_or(s.len() - 1)
            } else {
                let next = (after + 1..s.len()).find(|&j| is_declaration(j));
                next.unwrap_or(s.len()) - 1
            };
            let name = s.tokens()[i + 1..after].iter();
            scopes.push(Scope {
                start: i,
                end,
                is_global: name.flat_map(|t| &t.value).all(u8::is_ascii_whitespace),
            });
            i = end;
        }
        i += 1;
    }
    let is_open_tag = |t: &Token| t.kind == Kind::OpenTag && t.value != b"<?=";
    if scopes.is_empty() && s.tokens().iter().any(is_open_tag) {
        scopes.push(Scope {
            start: usize::from(s.kind(0) == Kind::InlineHtml),
            end: s.len() - 1,
            is_global: true,
        });
    }
    scopes
}

/// The end of the class-like body, when one is declared at i.
fn class_end(s: &Stream, i: usize) -> Option<Option<usize>> {
    let is_class = s.is_any_keyword(Some(i), &[b"class", b"interface", b"trait"])
        || (s.is_keyword(Some(i), b"enum") && s.next_meaningful(i).is_some_and(|n| is_name(s, n)));
    if !is_class {
        return None;
    }
    let mut open = s.next_punct(i, &[b"(", b"{"]);
    if s.is_punct(open, b"(") {
        open = open
            .and_then(|open| s.match_forward(open))
            .and_then(|close| s.next_punct(close, &[b"{"]));
    }
    Some(open.and_then(|open| s.match_forward(open)))
}

/// The names of the functions declared outside of classes.
fn declared_functions(s: &Stream) -> Vec<usize> {
    let mut names = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if let Some(end) = class_end(s, i) {
            let Some(end) = end else {
                break;
            };
            i = end;
        } else if s.is_keyword(Some(i), b"function") && !s.is_keyword(s.prev_meaningful(i), b"use")
        {
            let mut name = s.next_meaningful(i);
            if s.is_punct(name, b"&") {
                name = name.and_then(|reference| s.next_meaningful(reference));
            }
            let Some(name) = name else {
                break;
            };
            if is_name(s, name) {
                names.push(name);
            }
            i = name;
        }
        i += 1;
    }
    names
}

/// The imports of one function or class; PHP-CS-Fixer skips the others.
pub fn imports(s: &Stream) -> Vec<Import> {
    let mut imports = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if let Some(end) = class_end(s, i) {
            let Some(end) = end else {
                break;
            };
            i = end;
        } else if s.is_keyword(Some(i), b"use") && !s.is_punct(s.prev_meaningful(i), b")") {
            imports.extend(import_at(s, i));
        }
        i += 1;
    }
    imports
}

fn import_at(s: &Stream, start: usize) -> Option<Import> {
    let ends = |&j: &usize| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag;
    let end = (start + 1..s.len()).find(ends)?;
    let mut next = s.next_meaningful(start);
    if s.is_keyword(next, b"const") || (start..end).any(|j| s.is_any_punct(Some(j), &[b",", b"{"]))
    {
        return None;
    }
    let is_function = s.is_keyword(next, b"function");
    if is_function {
        next = next.and_then(|function| s.next_meaningful(function));
    }
    let (mut full, mut short) = (Vec::new(), Vec::new());
    let mut has_alias = false;
    while let Some(j) = next.filter(|&j| j < end) {
        let t = s.at(j);
        if s.is_keyword(next, b"as") {
            has_alias = true;
        } else if matches!(t.kind, Kind::Ident | Kind::Keyword) {
            short.clear();
            short.extend_from_slice(&t.value);
            if !has_alias {
                full.extend_from_slice(&t.value);
            }
        } else if s.is_punct(next, b"\\") {
            full.push(b'\\');
        }
        next = s.next_meaningful(j);
    }
    (!short.is_empty()).then_some(Import {
        start,
        end,
        full,
        short,
        is_function,
    })
}

/// The name at i is the class of an attribute, not a part of its arguments.
pub fn is_attribute(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        let at = Some(j);
        match s.kind(j) {
            Kind::AttributeStart => return is_name(s, i) && depth == 0,
            Kind::AttributeEnd | Kind::OpenTag => return false,
            Kind::Variable if s.at(j).value != b"$" => return false,
            Kind::Punct if s.is_any_punct(at, &[b";", b"{"]) => return false,
            Kind::Punct if s.is_punct(at, b"(") => depth += 1,
            Kind::Punct if s.is_punct(at, b")") => depth -= 1,
            Kind::Keyword => {
                let is_function =
                    s.is_keyword(at, b"function") && !s.is_keyword(s.prev_meaningful(j), b"use");
                let ends = s.is_any_keyword(at, &[b"private", b"protected", b"public", b"return"]);
                if is_function || ends {
                    return false;
                }
            }
            _ => {}
        }
    }
    false
}

/// Drops the space next to the token at i. After a line comment, the line break
/// that ends the comment stays.
pub fn clear_space_next_to(s: &mut Stream, i: usize, after: bool) {
    let is_filled = |j: &usize| !s.at(*j).value.is_empty();
    let space = if after {
        (i + 1..s.len()).find(is_filled)
    } else {
        (0..i).rev().find(is_filled)
    };
    let Some(space) = space.filter(|&j| s.kind(j) == Kind::Whitespace) else {
        return;
    };
    if space > 0 && s.kind(space - 1) == Kind::Comment && s.at(space - 1).is_line_comment() {
        let v = &s.at(space).value;
        let len = match v.as_slice() {
            [b'\r', b'\n', ..] => 2,
            [b'\r' | b'\n', ..] => 1,
            _ => 0,
        };
        if len > 0 {
            let line_break = v[..len].to_vec();
            s.set_value(space, line_break);
            return;
        }
    }
    s.clear(space);
}

/// Unwraps "name(argument)": drops the name, a "\" before it, both parentheses
/// and a trailing comma.
pub fn unwrap_call(s: &mut Stream, name: usize, open: usize, close: usize) {
    s.clear_and_merge_space(close);
    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        s.clear_and_merge_space(comma);
    }
    s.clear_and_merge_space(open);
    s.clear_and_merge_space(name);
    if let Some(slash) = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        s.clear_and_merge_space(slash);
    }
}
