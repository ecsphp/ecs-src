//! The token list PHP_CodeSniffer builds: tokens end at each line break, a line
//! comment owns its one, strings with variables, names and casts are one token,
//! and a doc comment is split into its parts. Port of blink's `slvFile`.

use std::cell::OnceCell;

use crate::lexer::lex;
use crate::phpcs::{char_count, expand_tabs, is_annotation, is_doc_block};
use crate::phpcs_scope::PhpcsScopes;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// What PHP's trim() removes.
const TRIMMED: &[u8] = b" \t\n\r\0\x0b";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocPart {
    Open,
    Close,
    Space,
    Star,
    Tag,
    Text,
}

pub struct PhpcsToken {
    pub kind: Kind,
    pub doc: Option<DocPart>,
    start: usize,
    end: usize,
    /// The text with spaces for its tabs.
    expanded: Option<Vec<u8>>,
    pub line: usize,
    /// Starts at 1.
    pub column: usize,
    /// Columns without the line break.
    pub length: usize,
    /// A line of a heredoc or nowdoc.
    pub heredoc: bool,
    /// A line of a string with variables.
    pub interpolated: bool,
    /// The other bracket of the pair.
    pub partner: Option<usize>,
    /// The innermost bracket around the token.
    pub outer: Option<usize>,
}

pub struct PhpcsFile {
    pub src: Vec<u8>,
    pub toks: Vec<PhpcsToken>,
    /// The first line break of the file.
    pub eol: &'static [u8],
    scopes: OnceCell<PhpcsScopes>,
}

pub fn ltrim(v: &[u8]) -> &[u8] {
    let start = v.iter().position(|c| !TRIMMED.contains(c));
    &v[start.unwrap_or(v.len())..]
}

pub fn rtrim(v: &[u8]) -> &[u8] {
    let end = v.iter().rposition(|c| !TRIMMED.contains(c));
    &v[..end.map_or(0, |end| end + 1)]
}

pub fn trim(v: &[u8]) -> &[u8] {
    ltrim(rtrim(v))
}

pub fn spaces(n: usize) -> Vec<u8> {
    vec![b' '; n]
}

impl PhpcsFile {
    pub fn new(src: Vec<u8>) -> Self {
        let toks = split_yield_from(comments_with_spaces(lex(&src)));
        let eol = first_line_break(&src);
        let mut file = PhpcsFile {
            toks: split(&toks, eol),
            src,
            eol,
            scopes: OnceCell::new(),
        };
        file.set_positions();
        file.match_brackets();
        file
    }

    pub fn scopes(&self) -> &PhpcsScopes {
        self.scopes.get_or_init(|| PhpcsScopes::new(self))
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.toks.len()
    }

    /// The source text of the token.
    pub fn orig(&self, i: usize) -> &[u8] {
        &self.src[self.toks[i].start..self.toks[i].end]
    }

    /// The text of the token with spaces for its tabs.
    pub fn content(&self, i: usize) -> &[u8] {
        match &self.toks[i].expanded {
            Some(v) => v,
            None => self.orig(i),
        }
    }

    pub fn start(&self, i: usize) -> usize {
        self.toks[i].start
    }

    pub fn kind(&self, i: usize) -> Kind {
        self.toks[i].kind
    }

    pub fn doc(&self, i: usize) -> Option<DocPart> {
        self.toks[i].doc
    }

    pub fn line(&self, i: usize) -> usize {
        self.toks[i].line
    }

    pub fn column(&self, i: usize) -> usize {
        self.toks[i].column
    }

    pub fn length(&self, i: usize) -> usize {
        self.toks[i].length
    }

    pub fn partner(&self, i: usize) -> Option<usize> {
        self.toks[i].partner
    }

    /// The closing bracket of the opening one at i.
    pub fn closer(&self, i: usize) -> Option<usize> {
        self.partner(i).filter(|&close| close > i)
    }

    /// The token at i is the punctuation v.
    pub fn is(&self, i: impl Into<Option<usize>>, v: &[u8]) -> bool {
        i.into()
            .is_some_and(|i| i < self.len() && self.kind(i) == Kind::Punct && self.orig(i) == v)
    }

    pub fn is_any(&self, i: impl Into<Option<usize>>, values: &[&[u8]]) -> bool {
        let i = i.into();
        values.iter().any(|v| self.is(i, v))
    }

    /// The token at i is the keyword v, in any case.
    pub fn is_keyword(&self, i: impl Into<Option<usize>>, v: &[u8]) -> bool {
        i.into().is_some_and(|i| {
            i < self.len() && self.kind(i) == Kind::Keyword && self.orig(i).eq_ignore_ascii_case(v)
        })
    }

    pub fn is_any_keyword(&self, i: impl Into<Option<usize>>, values: &[&[u8]]) -> bool {
        let i = i.into();
        values.iter().any(|v| self.is_keyword(i, v))
    }

    pub fn is_space(&self, i: usize) -> bool {
        i < self.len() && self.kind(i) == Kind::Whitespace
    }

    /// The token at i is whitespace or a comment.
    pub fn is_empty(&self, i: usize) -> bool {
        matches!(
            self.kind(i),
            Kind::Whitespace | Kind::Comment | Kind::DocComment
        )
    }

    /// The comment at i is a "phpcs:ignore" or the like.
    pub fn is_annotation(&self, i: usize) -> bool {
        matches!(self.kind(i), Kind::Comment | Kind::DocComment) && is_annotation(self.content(i))
    }

    /// The token at i is a comment, but no doc comment or annotation.
    pub fn is_plain_comment(&self, i: usize) -> bool {
        self.kind(i) == Kind::Comment && !self.is_annotation(i)
    }

    /// The token at i is a string without variables.
    pub fn is_constant_string(&self, i: usize) -> bool {
        let t = &self.toks[i];
        t.kind == Kind::String && !t.heredoc && !t.interpolated
    }

    /// The first token from start on that matches.
    pub fn next(&self, start: usize, matches: impl Fn(usize) -> bool) -> Option<usize> {
        (start..self.len()).find(|&i| matches(i))
    }

    /// The last token before end that matches.
    pub fn prev(&self, end: usize, matches: impl Fn(usize) -> bool) -> Option<usize> {
        (0..end).rev().find(|&i| matches(i))
    }

    /// The first token from start on that is neither whitespace nor a comment.
    pub fn next_effective(&self, start: usize) -> Option<usize> {
        self.next(start, |i| !self.is_empty(i))
    }

    /// The last token before end that is neither whitespace nor a comment.
    pub fn prev_effective(&self, end: usize) -> Option<usize> {
        self.prev(end, |i| !self.is_empty(i))
    }

    pub fn next_non_space(&self, start: usize) -> Option<usize> {
        self.next(start, |i| !self.is_space(i))
    }

    pub fn prev_non_space(&self, end: usize) -> Option<usize> {
        self.prev(end, |i| !self.is_space(i))
    }

    pub fn first_on_line(&self, i: usize) -> usize {
        self.prev(i, |j| self.line(j) != self.line(i))
            .map_or(0, |j| j + 1)
    }

    /// The first token on the line of i that is not whitespace.
    pub fn first_text_on_line(&self, i: usize) -> usize {
        self.next_non_space(self.first_on_line(i))
            .map_or(i, |first| first.min(i))
    }

    /// The opening bracket around i that is a "(".
    pub fn outer_paren(&self, i: usize) -> Option<usize> {
        self.around(i).find(|&open| self.is(open, b"("))
    }

    /// The opening brackets around i, innermost first.
    pub fn around(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.toks[i].outer, |&open| self.toks[open].outer)
    }

    /// The "{" of bodies around i, innermost first.
    pub fn bodies(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.around(i).filter(|&open| self.opens_body(open))
    }

    /// The "{" starts a body, not a dynamic name.
    pub fn opens_body(&self, open: usize) -> bool {
        self.is(open, b"{")
            && self.closer(open).is_some()
            && self.prev_effective(open).is_none_or(|p| {
                self.kind(p) != Kind::Variable && !self.is_any(p, &[b"->", b"?->", b"::", b"$"])
            })
    }

    /// The keyword that a "{" belongs to.
    pub fn brace_owner(&self, open: usize) -> Option<usize> {
        let mut i = open;
        while i > 0 {
            i -= 1;
            match self.kind(i) {
                Kind::Variable => return None,
                Kind::Punct => match self.orig(i) {
                    b")" | b"]" => i = self.partner(i).unwrap_or(i),
                    b";" | b"{" | b"}" | b"(" | b"[" | b"->" | b"?->" | b"::" | b"=" => {
                        return None;
                    }
                    _ => {}
                },
                _ if self.is_any_keyword(i, BODY_OWNERS) || self.is_keyword(i, b"namespace") => {
                    return Some(i);
                }
                _ => {}
            }
        }
        None
    }

    /// The keyword that a "{" or "}" belongs to, the "use" of a trait too.
    pub fn scope_condition(&self, i: usize) -> Option<usize> {
        let open = if self.is(i, b"}") {
            self.partner(i)?
        } else {
            i
        };
        let before = self.prev(open, |j| {
            !self.is_empty(j) && self.kind(j) != Kind::Ident && !self.is(j, b",")
        });
        before
            .filter(|&j| self.is_keyword(j, b"use"))
            .or_else(|| self.brace_owner(open))
    }

    /// The keyword declares a class, interface, trait or enum.
    pub fn is_class_like(&self, owner: usize) -> bool {
        self.is_any_keyword(owner, &[b"class", b"interface", b"trait", b"enum"])
    }

    /// The "function" at i belongs to a closure.
    pub fn is_closure(&self, i: usize) -> bool {
        let mut next = self.next_effective(i + 1);
        if let Some(amp) = next.filter(|&j| self.is(j, b"&")) {
            next = self.next_effective(amp + 1);
        }
        self.is(next, b"(")
    }

    /// The "use" at i is a keyword, not the name of a member.
    pub fn is_use(&self, i: impl Into<Option<usize>>) -> bool {
        i.into().is_some_and(|i| {
            let prev = self.prev_effective(i);
            self.is_keyword(i, b"use")
                && !self.is_member_access(prev)
                && !self.is_keyword(prev, b"function")
        })
    }

    pub fn is_member_access(&self, i: impl Into<Option<usize>>) -> bool {
        self.is_any(i, &[b"->", b"?->", b"::"])
    }

    /// The token at i is the "function" of a function or method with a name.
    pub fn is_named_function(&self, i: usize) -> bool {
        self.is_keyword(i, b"function")
            && !self.is_closure(i)
            && !self.is_use(self.prev_effective(i))
            && !self.toks[i].outer.is_some_and(|open| {
                self.is(open, b"{") && self.is(self.prev_effective(open), b"\\")
            })
    }

    /// The "class" at i belongs to an anonymous class.
    pub fn is_anonymous_class(&self, i: usize) -> bool {
        let next = self.next_effective(i + 1);
        self.is_keyword(i, b"class")
            && (self.is_any(next, &[b"(", b"{"])
                || self.is_any_keyword(next, &[b"extends", b"implements"]))
    }

    /// The word at i is the name of a named argument.
    pub fn is_argument_name(&self, i: usize) -> bool {
        matches!(self.kind(i), Kind::Ident | Kind::Keyword)
            && !self.orig(i).contains(&b'\\')
            && self.is(self.next_effective(i + 1), b":")
            && self.is_any(self.prev_effective(i), &[b"(", b","])
    }

    /// The "[" at i starts an array, not an access.
    pub fn is_short_array(&self, i: usize) -> bool {
        if !self.is(i, b"[") || self.partner(i).is_none() {
            return false;
        }
        let Some(p) = self.prev_effective(i) else {
            return true;
        };
        match self.kind(p) {
            Kind::Variable | Kind::Ident | Kind::String => false,
            Kind::Punct => match self.orig(p) {
                b"]" | b"->" | b"?->" => false,
                b"}" => self.partner(p).is_some_and(|open| self.opens_body(open)),
                b")" => self.partner(p).is_some_and(|open| {
                    self.is_any_keyword(
                        self.prev_effective(open),
                        &[
                            b"if", b"elseif", b"while", b"for", b"foreach", b"switch", b"catch",
                            b"declare", b"match",
                        ],
                    )
                }),
                _ => true,
            },
            _ => true,
        }
    }

    /// The brackets of the array that starts at i.
    pub fn array_brackets(&self, i: usize) -> Option<(usize, usize)> {
        let open = if self.is_short_array(i) {
            i
        } else if self.is_keyword(i, b"array") {
            self.next_effective(i + 1)
                .filter(|&open| self.is(open, b"("))?
        } else {
            return None;
        };
        Some((open, self.closer(open)?))
    }

    /// The close tag of the attribute around i.
    pub fn attribute_closer(&self, i: usize) -> Option<usize> {
        match self.kind(i) {
            Kind::AttributeEnd => Some(i),
            Kind::AttributeStart => self.closer(i),
            _ => self
                .around(i)
                .find(|&open| self.kind(open) == Kind::AttributeStart)
                .and_then(|open| self.closer(open)),
        }
    }

    /// The start of the doc comment that the token at i is a part of.
    pub fn doc_opener(&self, i: usize) -> usize {
        self.prev(i + 1, |j| self.doc(j) == Some(DocPart::Open))
            .unwrap_or(i)
    }

    /// The end of the body that the token at i opens, its "{" or its keyword.
    pub fn scope_closer(&self, i: usize) -> Option<usize> {
        if self.is(i, b"{") {
            return self.closer(i).filter(|_| self.opens_body(i));
        }
        if self.is_keyword(i, b"fn") {
            return self.arrow_end(i);
        }
        if !self.is_any_keyword(i, BODY_OWNERS) {
            return None;
        }
        let mut j = i + 1;
        while j < self.len() {
            if self.is_any(j, &[b"(", b"["]) {
                j = self.partner(j)?;
            } else if self.is(j, b"{") {
                return self.partner(j);
            } else if self.is(j, b";")
                || (self.is(j, b":") && !self.is_any_keyword(i, &[b"function", b"enum"]))
            {
                return None;
            }
            j += 1;
        }
        None
    }

    /// The token that ends the expression of the arrow function at i.
    pub fn arrow_end(&self, i: usize) -> Option<usize> {
        let mut arrow = i + 1;
        while !self.is(arrow, b"=>") {
            if arrow >= self.len() || self.is_any(arrow, &[b";", b"{"]) {
                return None;
            }
            if self.is(arrow, b"(") {
                arrow = self.partner(arrow).unwrap_or(arrow);
            }
            arrow += 1;
        }
        let last_in = |end: usize| {
            self.prev_effective(end)
                .filter(|&j| j > arrow)
                .unwrap_or(end)
        };
        let mut last_end = None;
        let mut nested = None;
        let mut in_ternary = false;
        let mut j = arrow;
        loop {
            j += 1;
            let t = self.toks.get(j)?;
            if self.is(j, b"}")
                && let Some(open) = t.partner
                && let Some(owner) = self.brace_owner(open)
                && self.is_keyword(owner, b"match")
            {
                if arrow < owner {
                    continue;
                }
                return last_end.or(Some(last_in(j)));
            }
            if self.is(j, b":") && in_ternary {
                in_ternary = false;
                continue;
            }
            if matches!(t.kind, Kind::OpenTag | Kind::CloseTag)
                || self.is_any(j, &[b":", b",", b";", b")", b"]", b"}"])
            {
                if last_end.is_some() && t.partner.is_some_and(|open| open < arrow) {
                    return Some(last_in(j));
                }
                return Some(j);
            }
            if nested == Some(j) && !in_ternary {
                return Some(j);
            }
            // a nested arrow function is skipped whole, return type included
            if self.is_keyword(j, b"fn")
                && let Some(end) = self.arrow_end(j)
            {
                nested = Some(end);
                j = end - 1;
                continue;
            }
            if !self.is_keyword(j, b"fn")
                && let Some(close) = self.scope_closer(j)
            {
                j = close - 1;
                continue;
            }
            let open = if self.is_any_keyword(j, &[b"array", b"list"]) {
                self.next_effective(j + 1).filter(|&o| self.is(o, b"("))
            } else {
                Some(j).filter(|&j| self.is_any(j, &[b"(", b"[", b"{"]))
            };
            if let Some(close) = open.and_then(|open| self.partner(open)) {
                j = close;
                last_end = Some(j);
            } else if self.is(j, b"?") {
                in_ternary = true;
            }
        }
    }

    fn set_positions(&mut self) {
        let (mut line, mut column) = (1, 1);
        for i in 0..self.toks.len() {
            let t = &self.toks[i];
            let orig = &self.src[t.start..t.end];
            let mut length = char_count(orig);
            let mut expanded = None;
            let has_tabs = matches!(
                t.kind,
                Kind::Whitespace
                    | Kind::Comment
                    | Kind::DocComment
                    | Kind::String
                    | Kind::InlineHtml
            );
            if has_tabs && orig.contains(&b'\t') {
                let (v, end) = expand_tabs(orig, column - 1);
                length = end + 1 - column;
                expanded = Some(v);
            }
            // known by their length without a "\"
            let is_constant = [&b"\\true"[..], b"\\false", b"\\null"]
                .iter()
                .any(|v| orig.eq_ignore_ascii_case(v));
            if t.kind == Kind::Ident && is_constant {
                length -= 1;
            }
            let breaks = usize::from(orig.contains(&b'\n')) + usize::from(orig.ends_with(b"\r\n"));
            let t = &mut self.toks[i];
            t.line = line;
            t.column = column;
            t.expanded = expanded;
            t.length = length - breaks;
            if breaks > 0 {
                line += 1;
                column = 1;
            } else {
                column += length;
            }
        }
    }

    /// Each type of bracket on its own, like Tokenizer::createTokenMap.
    fn match_brackets(&mut self) {
        let mut open: [Vec<usize>; 4] = Default::default();
        for i in 0..self.toks.len() {
            let (stack, opens) = match (self.kind(i), self.orig(i)) {
                (Kind::AttributeStart, _) => (0, true),
                (Kind::AttributeEnd, _) => (0, false),
                (Kind::Punct, b"(") => (1, true),
                (Kind::Punct, b")") => (1, false),
                (Kind::Punct, b"[") => (2, true),
                (Kind::Punct, b"]") => (2, false),
                (Kind::Punct, b"{") => (3, true),
                (Kind::Punct, b"}") => (3, false),
                _ => continue,
            };
            if opens {
                open[stack].push(i);
            } else if let Some(opener) = open[stack].pop() {
                self.toks[opener].partner = Some(i);
                self.toks[i].partner = Some(opener);
            }
        }
        let mut around: Vec<(usize, usize)> = Vec::new();
        for i in 0..self.toks.len() {
            while around.last().is_some_and(|&(_, close)| close <= i) {
                around.pop();
            }
            self.toks[i].outer = around.last().map(|&(open, _)| open);
            if let Some(close) = self.closer(i) {
                around.push((i, close));
            }
        }
    }
}

/// The keywords with a body in braces.
const BODY_OWNERS: &[&[u8]] = &[
    b"function",
    b"class",
    b"interface",
    b"trait",
    b"enum",
    b"match",
    b"switch",
    b"if",
    b"elseif",
    b"else",
    b"for",
    b"foreach",
    b"while",
    b"do",
    b"try",
    b"catch",
    b"finally",
    b"declare",
];

fn first_line_break(src: &[u8]) -> &'static [u8] {
    let at = src.iter().position(|c| matches!(c, b'\r' | b'\n'));
    match at.map(|at| &src[at..]) {
        Some([b'\r', b'\n', ..]) => b"\r\n",
        Some([b'\r', ..]) => b"\r",
        _ => b"\n",
    }
}

struct Splitter {
    toks: Vec<PhpcsToken>,
    at: usize,
}

impl Splitter {
    /// Adds the next len bytes of the source as one token.
    fn push(&mut self, kind: Kind, len: usize) -> &mut PhpcsToken {
        self.toks.push(PhpcsToken {
            kind,
            doc: None,
            start: self.at,
            end: self.at + len,
            expanded: None,
            line: 0,
            column: 0,
            length: 0,
            heredoc: false,
            interpolated: false,
            partner: None,
            outer: None,
        });
        self.at += len;
        self.toks.last_mut().unwrap()
    }

    /// Adds one token per line of v.
    fn push_lines(&mut self, kind: Kind, v: &[u8], interpolated: bool) {
        let heredoc = kind == Kind::String && split_binary_prefix(v).1.starts_with(b"<<<");
        for line in v.split_inclusive(|&c| c == b'\n') {
            let t = self.push(kind, line.len());
            t.heredoc = heredoc;
            t.interpolated = interpolated;
        }
    }

    fn push_doc(&mut self, part: DocPart, len: usize) {
        self.push(Kind::DocComment, len).doc = Some(part);
    }

    /// Tokenizers\Comment::tokenizeString.
    fn push_doc_comment(&mut self, v: &[u8], eol: &[u8]) {
        let is_mark = |c: &u8| matches!(c, b'/' | b'*');
        let mut open = v.iter().take_while(|c| is_mark(c)).count();
        if open == v.len() && v.ends_with(b"*/") {
            open -= 2;
        }
        self.push_doc(DocPart::Open, open);
        let rest = &v[open..];
        let close = rest.iter().rev().take_while(|c| is_mark(c)).count();
        let mut body = &rest[..rest.len() - close];
        let mut is_first = true;
        while !body.is_empty() {
            let end = find(body, eol).map_or(body.len(), |at| at + eol.len());
            let (line, next) = body.split_at(end);
            self.push_doc_line(line, eol, is_first);
            is_first = false;
            body = next;
        }
        self.push_doc(DocPart::Close, close);
    }

    fn push_doc_line(&mut self, line: &[u8], eol: &[u8], is_first: bool) {
        let mut at = self.push_doc_space(line);
        if at < line.len() && !is_first && line[at] == b'*' {
            self.push_doc(DocPart::Star, 1);
            at += 1;
        }
        at += self.push_doc_space(&line[at..]);
        if line.get(at) == Some(&b'@') {
            let is_space = |c: &u8| matches!(c, b' ' | b'\t'..=b'\r');
            let tag = line[at + 1..].iter().take_while(|c| !is_space(c)).count() + 1;
            let is_command = line
                .get(at..at + 7)
                .is_some_and(|v| v.eq_ignore_ascii_case(b"@phpcs:"));
            if tag > 1 && !is_command {
                self.push_doc(DocPart::Tag, tag);
                at += tag;
                at += self.push_doc_space(&line[at..]);
            }
        }
        let text = &line[at..];
        let len = text.len() - if text.ends_with(eol) { eol.len() } else { 0 };
        if len > 0 {
            self.push_doc(DocPart::Text, len);
        }
        if len < text.len() {
            self.push_doc(DocPart::Space, eol.len());
        }
    }

    fn push_doc_space(&mut self, v: &[u8]) -> usize {
        let len = v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
        if len > 0 {
            self.push_doc(DocPart::Space, len);
        }
        len
    }
}

pub fn find(v: &[u8], needle: &[u8]) -> Option<usize> {
    v.windows(needle.len()).position(|w| w == needle)
}

/// The tokens of PHP_CodeSniffer, without positions and brackets.
fn split(toks: &[Token], eol: &[u8]) -> Vec<PhpcsToken> {
    let mut out = Splitter {
        toks: Vec::with_capacity(toks.len()),
        at: 0,
    };
    let len = |from: usize, to: usize| toks[from..=to].iter().map(|t| t.value.len()).sum();
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        let next = toks.get(i + 1);
        if let Some(end) = name_end(toks, i) {
            out.push(Kind::Ident, len(i, end));
            i = end;
        } else if let Some(end) = cast_end(toks, i) {
            out.push(Kind::Punct, len(i, end));
            i = end;
        } else if t.kind == Kind::String && t.part == Part::Head {
            let end = (i..toks.len())
                .find(|&j| toks[j].kind == Kind::String && toks[j].part == Part::Tail)
                .unwrap_or(toks.len() - 1);
            let v: Vec<u8> = toks[i..=end]
                .iter()
                .flat_map(|t| t.value.to_vec())
                .collect();
            out.push_lines(Kind::String, &v, true);
            i = end;
        } else if (t.is_line_comment() || t.kind == Kind::CloseTag)
            && let Some(next) =
                next.filter(|n| matches!(n.kind, Kind::Whitespace | Kind::InlineHtml))
        {
            // PHP ends them with the line break behind
            let newline = match next.value.as_slice() {
                [b'\r', b'\n', ..] => 2,
                [b'\n', ..] => 1,
                _ => 0,
            };
            out.push(t.kind, t.value.len() + newline);
            if newline > 0 {
                out.push_lines(next.kind, &next.value[newline..], false);
                i += 1;
            }
        } else if is_doc_block(t) {
            out.push_doc_comment(&t.value, eol);
        } else {
            out.push_lines(t.kind, &t.value, false);
        }
        i += 1;
    }
    out.toks
}

/// PHP_CodeSniffer keeps the spaces at the end of a line comment in it.
fn comments_with_spaces(mut toks: Vec<Token>) -> Vec<Token> {
    for i in 1..toks.len() {
        if toks[i].kind != Kind::Whitespace || !toks[i - 1].is_line_comment() {
            continue;
        }
        let space = toks[i].value.to_vec();
        let is_blank = |c: &&u8| matches!(c, b' ' | b'\t');
        let (blanks, rest) = space.split_at(space.iter().take_while(is_blank).count());
        toks[i - 1].value = [toks[i - 1].value.as_slice(), blanks].concat().into();
        toks[i].value = rest.into();
    }
    toks.retain(|t| !t.value.is_empty());
    toks
}

/// Splits a "yield from" over several lines or with a comment in between.
fn split_yield_from(toks: Vec<Token>) -> Vec<Token> {
    let is_split = |t: &Token| {
        t.kind == Kind::Keyword
            && t.value.len() > 9
            && t.value[..5].eq_ignore_ascii_case(b"yield")
            && t.value[5..t.value.len() - 4]
                .iter()
                .any(|c| !matches!(c, b' ' | b'\t'))
    };
    if !toks.iter().any(is_split) {
        return toks;
    }
    let mut out = Vec::with_capacity(toks.len());
    for t in toks {
        if !is_split(&t) {
            out.push(t);
            continue;
        }
        let (head, from) = t.value.split_at(t.value.len() - 4);
        let mut inner = lex(&[b"<?php\n", &head[5..]].concat());
        inner[1].value.remove(0);
        out.push(Token::new(Kind::Keyword, &head[..5]));
        out.extend(inner.into_iter().skip(1).filter(|t| !t.value.is_empty()));
        out.push(Token::new(Kind::Keyword, from));
    }
    out
}

/// The last token of the qualified name that starts at i.
fn name_end(toks: &[Token], i: usize) -> Option<usize> {
    let is_separator = |j: usize| toks.get(j).is_some_and(|t| t.is(Kind::Punct, b"\\"));
    let is_name = |j: usize| {
        toks.get(j)
            .is_some_and(|t| matches!(t.kind, Kind::Ident | Kind::Keyword))
    };
    let mut next = i;
    if !is_separator(i) {
        if !is_name(i) {
            return None;
        }
        next += 1;
    }
    let mut end = None;
    while is_separator(next) && is_name(next + 1) {
        end = Some(next + 1);
        next += 2;
    }
    end
}

/// The ")" of the cast that starts at i.
fn cast_end(toks: &[Token], i: usize) -> Option<usize> {
    if !toks[i].is(Kind::Punct, b"(") {
        return None;
    }
    let skip_space = |j: usize| {
        let is_space = |t: &Token| {
            t.kind == Kind::Whitespace && t.value.iter().all(|c| matches!(c, b' ' | b'\t'))
        };
        j + usize::from(toks.get(j).is_some_and(is_space))
    };
    let name = skip_space(i + 1);
    toks.get(name).filter(|t| t.names_cast_type())?;
    let close = skip_space(name + 1);
    toks.get(close)?.is(Kind::Punct, b")").then_some(close)
}
