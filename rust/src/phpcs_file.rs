//! The token list PHP_CodeSniffer builds, and its fixer: tokens end at each
//! line break, a line comment owns its one, interpolated strings, names and
//! casts are one token. Port of the parts of blink's `slvFile` in use.

use std::borrow::Cow;
use std::collections::HashMap;

use crate::lexer::lex;
use crate::phpcs::expand_tabs;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// ECS gives up on a file that still changes after so many passes.
const MAX_PASSES: usize = 100;

pub struct PhpcsToken<'a> {
    pub kind: Kind,
    /// The source text.
    pub orig: Cow<'a, [u8]>,
    /// The text with its tabs turned into spaces.
    pub content: Cow<'a, [u8]>,
    pub line: usize,
    /// Starts at 1.
    pub column: usize,
    /// A line of a heredoc or nowdoc.
    pub heredoc: bool,
    /// A line of a string with variables.
    pub interpolated: bool,
    /// The matching bracket, for the closing ones too.
    pub closer: Option<usize>,
}

pub struct PhpcsFile<'a> {
    pub toks: Vec<PhpcsToken<'a>>,
    pub eol: &'static [u8],
    fixed: HashMap<usize, Vec<u8>>,
    pass: usize,
    in_conflict: bool,
    history: HashMap<usize, Fix>,
}

/// The last fix of a token, kept across passes.
struct Fix {
    current: Vec<u8>,
    previous: Vec<u8>,
    pass: usize,
}

/// Runs process on the file until a pass fixes nothing.
pub fn fix_phpcs_file(s: &mut Stream, process: impl Fn(&mut PhpcsFile)) -> bool {
    let mut src = s.render();
    let mut history = HashMap::new();
    let mut changed = false;
    for pass in 0..MAX_PASSES {
        let toks = lex(&src);
        let mut file = PhpcsFile::new(&toks);
        file.pass = pass;
        file.history = history;
        process(&mut file);
        let has_fixes = !file.fixed.is_empty();
        let next = if has_fixes { file.render() } else { Vec::new() };
        history = file.history;
        if !has_fixes || next == src {
            if changed {
                s.replace_range(0, s.len() - 1, toks);
            }
            return changed;
        }
        src = next;
        changed = true;
    }
    false
}

impl<'a> PhpcsFile<'a> {
    pub fn new(toks: &'a [Token]) -> Self {
        let mut file = PhpcsFile {
            toks: split(toks),
            eol: first_line_break(toks),
            fixed: HashMap::new(),
            pass: 0,
            in_conflict: false,
            history: HashMap::new(),
        };
        file.set_positions();
        file.match_brackets();
        file
    }

    fn render(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for i in 0..self.toks.len() {
            out.extend_from_slice(self.fixed_text(i));
        }
        out
    }

    /// The text of the token at i with its fix, like Fixer::getTokenContent.
    pub fn fixed_text(&self, i: usize) -> &[u8] {
        self.fixed
            .get(&i)
            .map_or(&*self.toks[i].orig, |v| v.as_slice())
    }

    /// Fixer::replaceToken: a token takes one fix per pass, and one that brings
    /// back the text before the last pass ends all fixing in this pass.
    pub fn replace(&mut self, i: usize, v: Vec<u8>) {
        if self.in_conflict || self.fixed.contains_key(&i) {
            return;
        }
        let pass = self.pass;
        if let Some(fix) = self.history.get_mut(&i) {
            if fix.previous == v && fix.pass + 1 == pass {
                self.in_conflict = true;
                return;
            }
            fix.previous = std::mem::replace(&mut fix.current, v.clone());
            fix.pass = pass;
        } else {
            let fix = Fix {
                current: v.clone(),
                previous: self.toks[i].orig.to_vec(),
                pass,
            };
            self.history.insert(i, fix);
        }
        self.fixed.insert(i, v);
    }

    /// Puts v in front of the token at i.
    pub fn prepend(&mut self, i: usize, v: &[u8]) {
        self.replace(i, [v, self.fixed_text(i)].concat());
    }

    pub fn is(&self, i: usize, v: &[u8]) -> bool {
        let t = self.toks.get(i);
        t.is_some_and(|t| t.kind == Kind::Punct && *t.orig == *v)
    }

    pub fn is_keyword(&self, i: usize, v: &[u8]) -> bool {
        let t = self.toks.get(i);
        t.is_some_and(|t| t.kind == Kind::Keyword && t.orig.eq_ignore_ascii_case(v))
    }

    /// The token at i is whitespace or a comment.
    pub fn is_empty(&self, i: usize) -> bool {
        matches!(
            self.toks[i].kind,
            Kind::Whitespace | Kind::Comment | Kind::DocComment
        )
    }

    pub fn prev_effective(&self, i: usize) -> Option<usize> {
        (0..i).rev().find(|&j| !self.is_empty(j))
    }

    pub fn next_effective(&self, i: usize) -> Option<usize> {
        (i + 1..self.toks.len()).find(|&j| !self.is_empty(j))
    }

    fn set_positions(&mut self) {
        let (mut line, mut column) = (1, 1);
        for t in &mut self.toks {
            t.line = line;
            t.column = column;
            let has_tabs = matches!(
                t.kind,
                Kind::Whitespace
                    | Kind::Comment
                    | Kind::DocComment
                    | Kind::String
                    | Kind::InlineHtml
            ) && t.orig.contains(&b'\t');
            if has_tabs {
                t.content = Cow::Owned(expand_tabs(&t.orig, column - 1).0);
            }
            if t.orig.contains(&b'\n') {
                line += 1;
                column = 1;
            } else {
                column += expand_tabs(&t.content, 0).1;
            }
        }
    }

    /// Each type of bracket on its own, like Tokenizer::createTokenMap.
    fn match_brackets(&mut self) {
        let mut open: [Vec<usize>; 4] = Default::default();
        for i in 0..self.toks.len() {
            let t = &self.toks[i];
            let (stack, opens) = match (t.kind, &*t.orig) {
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
                self.toks[opener].closer = Some(i);
                self.toks[i].closer = Some(opener);
            }
        }
    }
}

fn first_line_break(toks: &[Token]) -> &'static [u8] {
    for t in toks {
        if let Some(at) = t.value.iter().position(|c| matches!(c, b'\r' | b'\n')) {
            return match &t.value[at..] {
                [b'\n', ..] => b"\n",
                [_, b'\n', ..] => b"\r\n",
                _ => b"\r",
            };
        }
    }
    b"\n"
}

/// The tokens of PHP_CodeSniffer, without positions and brackets.
fn split(toks: &[Token]) -> Vec<PhpcsToken<'_>> {
    let mut out = Vec::with_capacity(toks.len());
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        if let Some(end) = name_end(toks, i).or_else(|| cast_end(toks, i)) {
            let kind = if t.value == b"(" {
                Kind::Punct
            } else {
                Kind::Ident
            };
            out.push(token(kind, Cow::Owned(join(&toks[i..=end]))));
            i = end + 1;
            continue;
        }
        if t.kind == Kind::String && t.part == Part::Head {
            let is_tail = |t: &Token| t.kind == Kind::String && t.part == Part::Tail;
            let end = (i..toks.len())
                .find(|&j| is_tail(&toks[j]))
                .unwrap_or(toks.len() - 1);
            let from = out.len();
            push_lines(&mut out, Kind::String, Cow::Owned(join(&toks[i..=end])));
            for line in &mut out[from..] {
                line.interpolated = true;
            }
            i = end + 1;
            continue;
        }
        let next = toks.get(i + 1);
        if (t.is_line_comment() || t.kind == Kind::CloseTag)
            && let Some(next) =
                next.filter(|n| matches!(n.kind, Kind::Whitespace | Kind::InlineHtml))
        {
            let newline = if next.value.starts_with(b"\r\n") {
                2
            } else {
                usize::from(next.value.starts_with(b"\n"))
            };
            if newline > 0 {
                let v = [&t.value[..], &next.value[..newline]].concat();
                out.push(token(t.kind, Cow::Owned(v)));
                push_lines(&mut out, next.kind, Cow::Borrowed(&next.value[newline..]));
                i += 2;
                continue;
            }
            out.push(token(t.kind, Cow::Borrowed(&t.value)));
        } else if t.kind == Kind::Keyword && t.value.len() > 9 && is_split_yield_from(&t.value) {
            push_yield_from(&mut out, &t.value);
        } else {
            push_lines(&mut out, t.kind, Cow::Borrowed(&t.value));
        }
        i += 1;
    }
    out
}

fn token(kind: Kind, orig: Cow<'_, [u8]>) -> PhpcsToken<'_> {
    PhpcsToken {
        kind,
        content: orig.clone(),
        orig,
        line: 0,
        column: 0,
        heredoc: false,
        interpolated: false,
        closer: None,
    }
}

fn join(toks: &[Token]) -> Vec<u8> {
    toks.iter().flat_map(|t| t.value.iter().copied()).collect()
}

/// Adds one token per line of v.
fn push_lines<'a>(out: &mut Vec<PhpcsToken<'a>>, kind: Kind, v: Cow<'a, [u8]>) {
    let heredoc = kind == Kind::String && split_binary_prefix(&v).1.starts_with(b"<<<");
    let mut add = |line: Cow<'a, [u8]>| {
        let mut t = token(kind, line);
        t.heredoc = heredoc;
        out.push(t);
    };
    match v {
        Cow::Borrowed(v) => v
            .split_inclusive(|&c| c == b'\n')
            .for_each(|line| add(Cow::Borrowed(line))),
        Cow::Owned(v) => v
            .split_inclusive(|&c| c == b'\n')
            .for_each(|line| add(Cow::Owned(line.to_vec()))),
    }
}

/// "yield from" over several lines or with a comment in between.
fn is_split_yield_from(v: &[u8]) -> bool {
    v[..5].eq_ignore_ascii_case(b"yield")
        && v[5..v.len() - 4].iter().any(|c| !matches!(c, b' ' | b'\t'))
}

fn push_yield_from(out: &mut Vec<PhpcsToken<'_>>, v: &[u8]) {
    let (head, from) = v.split_at(v.len() - 4);
    let (word, between) = head.split_at(5);
    out.push(token(Kind::Keyword, Cow::Owned(word.to_vec())));
    let mut inner = lex(&[b"<?php\n", between].concat());
    inner.remove(0);
    inner[0].value.remove(0);
    for t in split(&inner) {
        out.push(token(t.kind, Cow::Owned(t.orig.into_owned())));
    }
    out.push(token(Kind::Keyword, Cow::Owned(from.to_vec())));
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
