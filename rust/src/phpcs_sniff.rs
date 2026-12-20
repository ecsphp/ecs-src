//! Helpers of the Slevomat sniffs that join or split lines.

use std::ops::Range;

use crate::phpcs::spaces_to_tabs;
use crate::phpcs_file::{PhpcsFile, rtrim};
use crate::phpcs_fixer::PhpcsFixer;
pub use crate::phpcs_scope::is_inline_then;
use crate::token::Kind;

pub const ONE_INDENT: &[u8] = b"    ";

pub fn index_of(v: &[u8], needle: &[u8]) -> Option<usize> {
    v.windows(needle.len()).position(|w| w == needle)
}

impl PhpcsFile {
    /// First token in the range that accepts() takes.
    pub fn find(&self, range: Range<usize>, accepts: impl Fn(usize) -> bool) -> Option<usize> {
        (range.start..range.end.min(self.len())).find(|&i| accepts(i))
    }

    /// Last token in the range that accepts() takes.
    pub fn find_last(&self, range: Range<usize>, accepts: impl Fn(usize) -> bool) -> Option<usize> {
        (range.start..range.end.min(self.len()))
            .rev()
            .find(|&i| accepts(i))
    }

    /// First token after i that is no whitespace or comment.
    pub fn next_code(&self, i: usize) -> Option<usize> {
        self.next_effective(i + 1)
    }

    /// Last token before i that is no whitespace or comment.
    pub fn prev_code(&self, i: usize) -> Option<usize> {
        self.prev_effective(i)
    }

    pub fn is_trivia(&self, i: usize) -> bool {
        self.is_empty(i)
    }

    pub fn is_comment(&self, i: usize) -> bool {
        matches!(self.kind(i), Kind::Comment | Kind::DocComment)
    }

    pub fn is_variable(&self, i: impl Into<Option<usize>>) -> bool {
        let i = i.into().filter(|&i| i < self.len());
        i.is_some_and(|i| self.kind(i) == Kind::Variable && self.orig(i) != b"$")
    }

    /// The text of the tokens, with tabs as spaces.
    pub fn content_of(&self, range: Range<usize>) -> Vec<u8> {
        (range.start..range.end.min(self.len()))
            .flat_map(|i| self.content(i).iter().copied())
            .collect()
    }

    pub fn last_on_line(&self, i: usize) -> usize {
        let line = self.line(i);
        let after = (i + 1..self.len()).take_while(|&j| self.line(j) == line);
        after.last().unwrap_or(i)
    }

    pub fn first_code_on_line(&self, i: usize) -> usize {
        let first = self.first_on_line(i);
        self.find(first..i + 1, |j| self.kind(j) != Kind::Whitespace)
            .unwrap_or(i)
    }

    /// What is before i on its line.
    pub fn indentation(&self, i: usize) -> Vec<u8> {
        self.content_of(self.first_on_line(i)..i)
    }

    /// A string that goes on in the next line.
    pub fn has_string_over_lines(&self, range: Range<usize>) -> bool {
        let is_open = |i| self.kind(i) == Kind::String && self.orig(i).ends_with(b"\n");
        self.find(range, is_open).is_some()
    }

    /// The "[" at i opens an array, not an offset.
    pub fn opens_short_array(&self, i: usize) -> bool {
        if !self.is(i, b"[") || self.partner(i).is_none() {
            return false;
        }
        let Some(p) = self.prev_code(i) else {
            return true;
        };
        match self.kind(p) {
            Kind::Variable | Kind::Ident | Kind::String => false,
            Kind::Punct => match self.orig(p) {
                b"]" | b"->" | b"?->" => false,
                b"}" => self.closes_scope(p),
                b")" => self
                    .partner(p)
                    .is_some_and(|open| self.is_control_parenthesis(open)),
                _ => true,
            },
            _ => true,
        }
    }

    fn is_control_parenthesis(&self, open: usize) -> bool {
        const CONTROLS: &[&[u8]] = &[
            b"if", b"elseif", b"while", b"for", b"foreach", b"switch", b"catch", b"declare",
            b"match",
        ];
        self.is_any_keyword(self.prev_code(open), CONTROLS)
    }

    /// The "}" at i closes a body, not a dynamic name.
    pub fn closes_scope(&self, i: usize) -> bool {
        self.partner(i)
            .is_some_and(|open| open < i && self.opens_body(open))
    }

    /// The innermost bracket around i.
    pub fn enclosing(&self, i: usize) -> Option<usize> {
        self.around(i).next()
    }

    /// The innermost "{" of a body around i.
    pub fn enclosing_scope(&self, i: usize) -> Option<usize> {
        self.bodies(i).next()
    }

    /// The token at i is a name: no keyword, no "self", no "true".
    pub fn is_name(&self, i: usize) -> bool {
        const NO_NAMES: &[&[u8]] = &[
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
        if i >= self.len() || self.kind(i) != Kind::Ident {
            return false;
        }
        let v = self.orig(i).to_ascii_lowercase();
        if matches!(
            v.as_slice(),
            b"\\true" | b"\\false" | b"\\null" | b"\\exit" | b"\\die"
        ) {
            return false;
        }
        let is_constant = matches!(v.as_slice(), b"true" | b"false" | b"null");
        if !is_constant && !NO_NAMES.contains(&v.as_slice()) {
            return true;
        }
        // a member can have any name
        let p = self.prev_code(i);
        if self.is_member_operator(p) || self.is_any_keyword(p, &[b"function", b"const"]) {
            return true;
        }
        let next = self.next_code(i);
        is_constant && (self.is(next, b"(") || self.is(next, b"::"))
    }

    /// A name without a "\".
    pub fn is_plain_name(&self, i: usize) -> bool {
        self.is_name(i) && !self.orig(i).contains(&b'\\')
    }

    /// self, parent or static
    pub fn is_class_keyword(&self, i: usize) -> bool {
        let v = self.orig(i);
        let is_self = v.eq_ignore_ascii_case(b"self") || v.eq_ignore_ascii_case(b"parent");
        self.is_keyword(i, b"static")
            || (self.kind(i) == Kind::Ident && is_self && !self.is_name(i))
    }

    pub fn is_member_operator(&self, i: impl Into<Option<usize>>) -> bool {
        self.is_any(i, &[b"->", b"?->", b"::"])
    }

    /// The function at i is in a class.
    pub fn is_method(&self, function: usize) -> bool {
        let open = self.enclosing_scope(function);
        open.and_then(|open| self.brace_owner(open))
            .is_some_and(|owner| self.is_class_like(owner))
    }

    /// For each token, the "{" of the function around it.
    pub fn function_scopes(&self) -> Vec<Option<usize>> {
        let mut scopes = Vec::with_capacity(self.len());
        // the end of each body, and the function it is in
        let mut stack: Vec<(usize, Option<usize>)> = Vec::new();
        for i in 0..self.len() {
            while stack.last().is_some_and(|&(end, _)| end <= i) {
                stack.pop();
            }
            let current = stack.last().and_then(|&(_, function)| function);
            scopes.push(current);
            if self.is(i, b"{")
                && let Some(closer) = self.closer(i)
            {
                let is_function =
                    self.closes_scope(closer) && self.is_keyword(self.brace_owner(i), b"function");
                stack.push((closer, if is_function { Some(i) } else { current }));
            }
        }
        scopes
    }
}

impl PhpcsFixer {
    /// Replaces the token. Slevomat indents with tabs.
    pub fn replace_tabs(&self, i: usize, v: &[u8]) {
        self.replace(i, spaces_to_tabs(v));
    }

    pub fn add(&self, i: usize, v: &[u8]) {
        self.append(i, &spaces_to_tabs(v));
    }

    pub fn add_before(&self, i: usize, v: &[u8]) {
        self.prepend(i, &spaces_to_tabs(v));
    }

    pub fn remove(&self, range: Range<usize>) {
        range.for_each(|i| self.clear(i));
    }

    /// Puts v in the place of the tokens.
    pub fn change_range(&self, range: Range<usize>, v: &[u8]) {
        let start = range.start;
        self.remove(range);
        self.replace_tabs(start, v);
    }

    /// Removes the whitespace before i, as it is after the changes so far.
    pub fn remove_space_before(&self, i: usize) {
        for j in (1..i).rev() {
            let v = self.text(j);
            let is_blank = |c: &u8| matches!(c, b' ' | b'\t'..=b'\r');
            if v.is_empty() || !v.iter().all(is_blank) {
                break;
            }
            self.clear(j);
        }
    }
}

/// The bodies of the file, by keyword.
pub struct ScopeMap {
    pub code: Vec<&'static str>,
    pub condition: Vec<Option<usize>>,
    pub opener: Vec<Option<usize>>,
    pub closer: Vec<Option<usize>>,
    /// Keyword, opener and closer of all bodies.
    scopes: Vec<(usize, usize, usize)>,
}

impl ScopeMap {
    pub fn new(f: &PhpcsFile) -> Self {
        let all = f.scopes();
        let scopes = all.scopes.iter().enumerate().filter_map(|(i, scope)| {
            let opener = scope.opener.filter(|_| scope.condition == Some(i))?;
            Some((i, opener, scope.closer?))
        });
        ScopeMap {
            code: all.codes.clone(),
            condition: all.scopes.iter().map(|s| s.condition).collect(),
            opener: all.scopes.iter().map(|s| s.opener).collect(),
            closer: all.scopes.iter().map(|s| s.closer).collect(),
            scopes: scopes.collect(),
        }
    }

    /// How many scopes are around i.
    pub fn level(&self, i: usize) -> usize {
        let holds = |&&(_, opener, closer): &&(usize, usize, usize)| opener < i && i < closer;
        self.scopes.iter().filter(holds).count()
    }

    /// Searches back from start to end for a token that match accepts, over all
    /// brackets and not beyond a ";".
    pub fn find_back(
        &self,
        f: &PhpcsFile,
        start: usize,
        end: usize,
        accepts: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let mut i = start;
        while i >= end {
            if accepts(i) {
                return Some(i);
            }
            let is_closer = f.is_any(i, &[b")", b"]", b"}"]);
            if let Some(opener) = self.opener[i].filter(|_| self.closer[i] == Some(i)) {
                i = opener;
            } else if let Some(open) = f.partner(i).filter(|&open| is_closer && open < i) {
                i = open;
            } else if f.is(i, b";") {
                return None;
            }
            i = i.checked_sub(1)?;
        }
        None
    }

    /// The code with one level of indentation less.
    pub fn without_indent(
        &self,
        f: &PhpcsFile,
        range: Range<usize>,
        default_indent: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut in_heredoc = false;
        for i in range.clone() {
            let text = f.content(i);
            let starts_line = i == range.start || f.content(i - 1).ends_with(f.eol);
            if in_heredoc || !starts_line || text == f.eol {
                out.extend_from_slice(text);
            } else if let Some(text) = text.strip_prefix(ONE_INDENT) {
                out.extend_from_slice(text);
            } else {
                let is_text = |c: &u8| !b" \t\n\r\0\x0b".contains(c);
                let start = text.iter().position(is_text).unwrap_or(text.len());
                out.extend_from_slice(default_indent);
                out.extend_from_slice(&text[start..]);
            }
            match self.code[i] {
                "start_heredoc" => in_heredoc = true,
                "end_heredoc" => in_heredoc = false,
                _ => {}
            }
        }
        rtrim(&out).to_vec()
    }
}
