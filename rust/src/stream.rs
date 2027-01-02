//! Flat, mutable, index-addressable token stream: the PHP-CS-Fixer working
//! model. Port of blink's `internal/tokens`.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::calls::CallIndex;
use crate::index::Index;
use crate::lexer::lex;
use crate::phpcs_file::PhpcsFile;
use crate::token::{Kind, Text, Token};

pub struct Stream {
    toks: Vec<Token>,
    /// The file that the source is from.
    pub path: Option<PathBuf>,
    /// One indentation level, ECS's withSpacing(indentation: ...).
    indent: &'static str,
    /// Lets clear_empty_tokens skip the scan when no empty value was written.
    may_have_empty: bool,
    /// Built on demand, every change drops it.
    call_index: OnceCell<Rc<CallIndex>>,
    /// Like call_index.
    phpcs_file: OnceCell<Rc<PhpcsFile>>,
    /// Like call_index.
    index: OnceCell<Rc<Index>>,
    /// Like call_index.
    non_ascii: OnceCell<bool>,
}

/// One indentation level when none is configured.
pub const DEFAULT_INDENT: &str = "    ";

impl Stream {
    pub fn new(toks: Vec<Token>) -> Self {
        Stream {
            toks,
            path: None,
            indent: DEFAULT_INDENT,
            may_have_empty: true,
            call_index: OnceCell::new(),
            phpcs_file: OnceCell::new(),
            index: OnceCell::new(),
            non_ascii: OnceCell::new(),
        }
    }

    /// Replaces all tokens with those of src, the file stays the same.
    pub fn reload(&mut self, src: &[u8]) {
        let path = self.path.take();
        let indent = self.indent;
        *self = Stream::from_source(src);
        self.path = path;
        self.indent = indent;
    }

    /// One indentation level: the configured one, or four spaces.
    pub fn indent(&self) -> &'static str {
        self.indent
    }

    pub fn set_indent(&mut self, indent: &'static str) {
        self.indent = indent;
    }

    pub fn from_source(src: &[u8]) -> Self {
        Self::new(lex(src))
    }

    pub fn len(&self) -> usize {
        self.toks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.toks.is_empty()
    }

    pub fn at(&self, i: usize) -> &Token {
        &self.toks[i]
    }

    pub fn kind(&self, i: usize) -> Kind {
        self.toks[i].kind
    }

    pub fn tokens(&self) -> &[Token] {
        &self.toks
    }

    pub fn set(&mut self, i: usize, t: Token) {
        if same(&self.toks[i], &t) {
            return;
        }
        self.note_change(&t.value);
        self.toks[i] = t;
    }

    /// Replaces only the value of the token at i, keeping its kind.
    pub fn set_value(&mut self, i: usize, v: impl Into<Text>) {
        let v = v.into();
        if self.toks[i].value == v {
            return;
        }
        self.note_change(&v);
        self.toks[i].value = v;
    }

    pub fn remove_at(&mut self, i: usize) {
        self.drop_caches();
        self.toks.remove(i);
    }

    pub fn insert_at(&mut self, i: usize, t: Token) {
        self.note_change(&t.value);
        self.toks.insert(i, t);
    }

    /// Inserts ts at i in one splice.
    pub fn insert_slice_at(&mut self, i: usize, ts: Vec<Token>) {
        self.replace_range_exclusive(i, i, ts);
    }

    /// Inserts the tokens, each before the index that the stream had, in one pass.
    pub fn insert_all(&mut self, inserts: BTreeMap<usize, Vec<Token>>) -> bool {
        if inserts.is_empty() {
            return false;
        }
        self.drop_caches();
        let added: usize = inserts.values().map(Vec::len).sum();
        let mut toks = Vec::with_capacity(self.toks.len() + added);
        let mut old = std::mem::take(&mut self.toks).into_iter();
        let mut taken = 0;
        for (i, tokens) in inserts {
            toks.extend(old.by_ref().take(i - taken));
            taken = i;
            self.may_have_empty |= tokens.iter().any(|t| t.value.is_empty());
            toks.extend(tokens);
        }
        toks.extend(old);
        self.toks = toks;
        true
    }

    /// Swaps tokens [start, end] (inclusive) for repl.
    pub fn replace_range(&mut self, start: usize, end: usize, repl: Vec<Token>) {
        self.replace_range_exclusive(start, end + 1, repl);
    }

    fn replace_range_exclusive(&mut self, start: usize, end: usize, repl: Vec<Token>) {
        if end - start == repl.len()
            && self.toks[start..end]
                .iter()
                .zip(&repl)
                .all(|(a, b)| same(a, b))
        {
            return;
        }
        if repl.iter().any(|t| t.value.is_empty()) {
            self.may_have_empty = true;
        }
        self.drop_caches();
        self.toks.splice(start..end, repl);
    }

    fn drop_caches(&mut self) {
        self.call_index.take();
        self.phpcs_file.take();
        self.index.take();
        self.non_ascii.take();
    }

    fn note_change(&mut self, v: &[u8]) {
        self.drop_caches();
        if v.is_empty() {
            self.may_have_empty = true;
        }
    }

    /// Index of the delimiter matching the opener at i ("(", "{" or "[").
    pub fn match_forward(&self, i: usize) -> Option<usize> {
        let (open, close) = self.pair_at(i)?;
        if !matches!(open, b"(" | b"{" | b"[") {
            return None;
        }
        let mut depth = 0;
        for j in i..self.toks.len() {
            if let Some(d) = self.depth_step(j, open, close) {
                depth += d;
                if depth == 0 {
                    return Some(j);
                }
            }
        }
        None
    }

    /// Index of the delimiter matching the closer at i (")", "}" or "]").
    pub fn match_backward(&self, i: usize) -> Option<usize> {
        let (close, open) = self.pair_at(i)?;
        if !matches!(close, b")" | b"}" | b"]") {
            return None;
        }
        let mut depth = 0;
        for j in (0..=i).rev() {
            if let Some(d) = self.depth_step(j, close, open) {
                depth += d;
                if depth == 0 {
                    return Some(j);
                }
            }
        }
        None
    }

    /// The delimiter at i and its counterpart.
    fn pair_at(&self, i: usize) -> Option<(&'static [u8], &'static [u8])> {
        let t = self.toks.get(i)?;
        if t.kind != Kind::Punct {
            return None;
        }
        let pair: (&[u8], &[u8]) = match t.value.as_slice() {
            b"(" => (b"(", b")"),
            b"{" => (b"{", b"}"),
            b"[" => (b"[", b"]"),
            b")" => (b")", b"("),
            b"}" => (b"}", b"{"),
            b"]" => (b"]", b"["),
            _ => return None,
        };
        Some(pair)
    }

    fn depth_step(&self, j: usize, inc: &[u8], dec: &[u8]) -> Option<i32> {
        let t = &self.toks[j];
        if t.kind != Kind::Punct {
            return None;
        }
        if t.value == inc {
            Some(1)
        } else if t.value == dec {
            Some(-1)
        } else {
            None
        }
    }

    /// Index of the AttributeEnd closing the AttributeStart at i. Attributes
    /// never nest, so the next AttributeEnd is the match.
    pub fn attribute_end(&self, i: usize) -> Option<usize> {
        if self.toks.get(i)?.kind != Kind::AttributeStart {
            return None;
        }
        (i + 1..self.toks.len()).find(|&j| self.toks[j].kind == Kind::AttributeEnd)
    }

    /// Index of the AttributeStart matching the AttributeEnd at i.
    pub fn attribute_start_of(&self, i: usize) -> Option<usize> {
        if self.toks.get(i)?.kind != Kind::AttributeEnd {
            return None;
        }
        (0..i)
            .rev()
            .find(|&j| self.toks[j].kind == Kind::AttributeStart)
    }

    /// First token before i that is not whitespace or a comment, like
    /// Tokens::getPrevMeaningfulToken.
    pub fn prev_meaningful(&self, i: usize) -> Option<usize> {
        (0..i).rev().find(|&j| !self.toks[j].is_trivia())
    }

    /// First token after i that is not whitespace or a comment.
    pub fn next_meaningful(&self, i: usize) -> Option<usize> {
        (i + 1..self.toks.len()).find(|&j| !self.toks[j].is_trivia())
    }

    /// First token before i that is not whitespace (comments count).
    pub fn prev_non_whitespace(&self, i: usize) -> Option<usize> {
        (0..i)
            .rev()
            .find(|&j| self.toks[j].kind != Kind::Whitespace)
    }

    /// First token after i that is not whitespace (comments count).
    pub fn next_non_whitespace(&self, i: usize) -> Option<usize> {
        (i + 1..self.toks.len()).find(|&j| self.toks[j].kind != Kind::Whitespace)
    }

    /// The token at i is the punctuation v.
    pub fn is_punct(&self, i: Option<usize>, v: &[u8]) -> bool {
        i.is_some_and(|i| self.toks[i].is(Kind::Punct, v))
    }

    /// The token at i is the keyword name, in any case.
    pub fn is_keyword(&self, i: Option<usize>, name: &[u8]) -> bool {
        i.is_some_and(|i| {
            self.toks[i].kind == Kind::Keyword && self.toks[i].value.eq_ignore_ascii_case(name)
        })
    }

    /// The token at i is one of the punctuations.
    pub fn is_any_punct(&self, i: Option<usize>, values: &[&[u8]]) -> bool {
        i.is_some_and(|i| {
            let t = &self.toks[i];
            let v: &[u8] = &t.value;
            t.kind == Kind::Punct && values.contains(&v)
        })
    }

    /// The token at i is one of the keywords, in any case.
    pub fn is_any_keyword(&self, i: Option<usize>, names: &[&[u8]]) -> bool {
        i.is_some_and(|i| {
            let t = &self.toks[i];
            let v: &[u8] = &t.value;
            t.kind == Kind::Keyword && names.iter().any(|name| v.eq_ignore_ascii_case(name))
        })
    }

    /// First of the punctuations after i.
    pub fn next_punct(&self, i: usize, values: &[&[u8]]) -> Option<usize> {
        (i + 1..self.toks.len()).find(|&j| self.is_any_punct(Some(j), values))
    }

    /// Index of the type in the cast opened by the "(" at i. Casts are not lexed
    /// as one token, so "(type)" after a name, variable, ")" or "]" is no cast.
    pub fn cast_type_at(&self, i: usize) -> Option<usize> {
        let prev = self.prev_non_whitespace(i);
        self.phpcs_cast_type_at(i)
            .filter(|_| !self.is_punct(prev, b")"))
    }

    /// Like cast_type_at, but also sees the second cast in "(string) (int) $a".
    pub fn phpcs_cast_type_at(&self, i: usize) -> Option<usize> {
        if !self.is_punct(Some(i), b"(") {
            return None;
        }
        let skip_space = |j: usize| {
            j + usize::from(self.toks.get(j).is_some_and(|t| t.kind == Kind::Whitespace))
        };
        let type_idx = skip_space(i + 1);
        let t = self.toks.get(type_idx)?;
        if !t.names_cast_type() {
            return None;
        }
        if !self
            .toks
            .get(skip_space(type_idx + 1))?
            .is(Kind::Punct, b")")
        {
            return None;
        }
        let prev = self.prev_non_whitespace(i).map(|p| &self.toks[p]);
        if prev.is_some_and(|p| matches!(p.kind, Kind::Ident | Kind::Variable) || p.value == b"]") {
            return None;
        }
        Some(type_idx)
    }

    /// Tokens::isMonolithicPhp: one open tag and no inline HTML but a leading
    /// shebang line. T_CLOSE_TAG takes the newline right after "?>".
    pub fn is_monolithic_php(&self) -> bool {
        let (mut opens, mut html) = (0, 0);
        for (i, t) in self.toks.iter().enumerate() {
            match t.kind {
                Kind::OpenTag => opens += 1,
                Kind::InlineHtml => {
                    let after_close = i > 0 && self.toks[i - 1].kind == Kind::CloseTag;
                    if !(after_close && matches!(t.value.as_slice(), b"\n" | b"\r\n" | b"\r")) {
                        html += 1;
                    }
                }
                _ => {}
            }
        }
        let shebang = || {
            let t = &self.toks[0];
            let is_line =
                t.value.iter().filter(|&&c| c == b'\n').count() <= 1 && t.value.ends_with(b"\n");
            t.kind == Kind::InlineHtml && t.value.starts_with(b"#!") && is_line
        };
        opens == 1 && (html == 0 || (html == 1 && shebang()))
    }

    /// Drops empty tokens left by clearing, like Tokens::clearEmptyTokens.
    pub fn clear_empty_tokens(&mut self) {
        if self.may_have_empty {
            let len = self.toks.len();
            self.toks.retain(|t| !t.value.is_empty());
            if self.toks.len() != len {
                self.call_index.take();
            }
            self.may_have_empty = false;
        }
    }

    /// The calls in the file, found once until a token changes.
    pub fn call_index(&self) -> Rc<CallIndex> {
        let index = self
            .call_index
            .get_or_init(|| Rc::new(CallIndex::new(self)));
        Rc::clone(index)
    }

    /// The kinds and words of the tokens, found once until a token changes.
    pub fn index(&self) -> Rc<Index> {
        Rc::clone(self.index.get_or_init(|| Rc::new(Index::new(&self.toks))))
    }

    /// A token holds a byte outside ASCII. It reads every byte of the file, so
    /// unlike index() it is only found when asked for.
    pub fn has_non_ascii(&self) -> bool {
        *self
            .non_ascii
            .get_or_init(|| self.toks.iter().any(|t| !t.value.is_ascii()))
    }

    /// The file as PHP_CodeSniffer sees it, built once until a token changes.
    pub fn phpcs_file(&self) -> Rc<PhpcsFile> {
        let file = self
            .phpcs_file
            .get_or_init(|| Rc::new(PhpcsFile::new(self.render())));
        Rc::clone(file)
    }

    /// Hands over the PHP_CodeSniffer file of the current tokens.
    pub fn keep_phpcs_file(&mut self, file: Rc<PhpcsFile>) {
        self.phpcs_file = OnceCell::from(file);
    }

    /// Concatenates every token value back into source.
    pub fn render(&self) -> Vec<u8> {
        let n = self.toks.iter().map(|t| t.value.len()).sum();
        let mut out = Vec::with_capacity(n);
        for t in &self.toks {
            out.extend_from_slice(&t.value);
        }
        out
    }
}

/// Writing b over a changes nothing, so the caches can stay: pos is only the
/// offset the lexer found, which nothing reads.
fn same(a: &Token, b: &Token) -> bool {
    a.kind == b.kind && a.part == b.part && a.value == b.value
}
