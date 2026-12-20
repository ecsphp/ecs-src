//! Lexer and parsers of phpstan/phpdoc-parser, from blink's slevomat_phpdoc.go.
//! Go strings are bytes: the lexer and matchers index `as_bytes()`, and every
//! token boundary falls on an ASCII byte, so token values stay valid `&str`
//! slices. A Go panic(pdError{}) is `Err(ParseError)` here.

use super::{
    Field, NEGATED, NodeId, OPTIONAL, REFERENCE, TokType, Token, Tree, UNSEALED, VARIADIC,
    string_text,
};

/// A ParserException.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError;

type R<T> = Result<T, ParseError>;

fn is_letter(c: u8) -> bool {
    (c | 0x20) >= b'a' && (c | 0x20) <= b'z'
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

/// [a-z_\x80-\xFF] under the lexer's "i" flag.
fn is_name_start(c: u8) -> bool {
    is_letter(c) || c == b'_' || c >= 0x80
}

fn is_name_char(c: u8) -> bool {
    is_name_start(c) || is_digit(c)
}

/// PCRE's \s.
pub fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Lexer::tokenize: the first pattern matching at the current offset wins,
/// and lexing stops where none does.
pub fn lex(s: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut line = 1;
    let mut p = 0;
    while p < s.len() {
        let (n, t) = lex_one(s.as_bytes(), p);
        if n == 0 {
            break;
        }
        out.push(Token {
            v: s[p..p + n].to_string(),
            t,
            line,
        });
        if t == TokType::PhpdocEol {
            line += 1;
        }
        p += n;
    }
    if out.is_empty() {
        return vec![Token {
            v: String::new(),
            t: TokType::End,
            line: 1,
        }];
    }
    out.push(Token {
        v: String::new(),
        t: TokType::End,
        line,
    });
    out
}

fn this_at(s: &[u8], p: usize) -> bool {
    s.len() - p >= 5 && s[p + 1..p + 5].eq_ignore_ascii_case(b"this")
}

fn lex_one(s: &[u8], p: usize) -> (usize, TokType) {
    let at = |i: usize| if i < s.len() { s[i] } else { 0 };
    let c = s[p];
    let rest = &s[p..];
    if c == b' ' || c == b'\t' {
        let mut e = p;
        while e < s.len() && (s[e] == b' ' || s[e] == b'\t') {
            e += 1;
        }
        return (e - p, TokType::HorizontalWs);
    }
    let n = lex_identifier(s, p);
    if n > 0 {
        return (n, TokType::Identifier);
    }
    if c == b'$' {
        if this_at(s, p) && !is_name_char(at(p + 5)) {
            return (5, TokType::ThisVariable);
        }
        if is_name_start(at(p + 1)) {
            let mut e = p + 2;
            while e < s.len() && is_name_char(s[e]) {
                e += 1;
            }
            return (e - p, TokType::Variable);
        }
    }
    if c == b'&' {
        if is_reference(s, p + 1) {
            return (1, TokType::Reference);
        }
        return (1, TokType::Intersection);
    }
    let single = match c {
        b'|' => Some(TokType::Union),
        b'?' => Some(TokType::Nullable),
        b'!' => Some(TokType::Negated),
        b'(' => Some(TokType::OpenParentheses),
        b')' => Some(TokType::CloseParentheses),
        b'<' => Some(TokType::OpenAngleBracket),
        b'>' => Some(TokType::CloseAngleBracket),
        b'[' => Some(TokType::OpenSquareBracket),
        b']' => Some(TokType::CloseSquareBracket),
        b'{' => Some(TokType::OpenCurlyBracket),
        b'}' => Some(TokType::CloseCurlyBracket),
        b',' => Some(TokType::Comma),
        _ => None,
    };
    if let Some(t) = single {
        return (1, t);
    }
    if c == b'/' && at(p + 1) == b'/' {
        let n = lex_comment(s, p);
        if n > 0 {
            return (n, TokType::Comment);
        }
    }
    if rest.starts_with(b"...") {
        return (3, TokType::Variadic);
    }
    if rest.starts_with(b"::") {
        return (2, TokType::DoubleColon);
    }
    if rest.starts_with(b"=>") {
        return (2, TokType::DoubleArrow);
    }
    if rest.starts_with(b"->") {
        return (2, TokType::Arrow);
    }
    if c == b'=' {
        return (1, TokType::Equal);
    }
    if c == b':' {
        return (1, TokType::Colon);
    }
    if rest.starts_with(b"/**") && is_space(at(p + 3)) {
        if at(p + 3) == b' ' {
            return (4, TokType::OpenPhpdoc);
        }
        return (3, TokType::OpenPhpdoc);
    }
    if rest.starts_with(b"*/") {
        return (2, TokType::ClosePhpdoc);
    }
    if c == b'@' {
        let n = lex_tag(s, p);
        if n > 0 {
            return (n, TokType::PhpdocTag);
        }
        let n = lex_doctrine_tag(s, p);
        if n > 0 {
            return (n, TokType::DoctrineTag);
        }
    }
    if c == b'\r' || c == b'\n' {
        let mut e = p;
        if c == b'\r' {
            e += 1;
        }
        if at(e) == b'\n' {
            e += 1;
            while e < s.len() && (s[e] == b' ' || s[e] == b'\t') {
                e += 1;
            }
            if at(e) == b'*' && at(e + 1) != b'/' {
                e += 1;
                if at(e) == b' ' {
                    e += 1;
                }
            }
            return (e - p, TokType::PhpdocEol);
        }
    }
    let n = match_float(rest);
    if n > 0 {
        return (n, TokType::Float);
    }
    let n = match_int(rest);
    if n > 0 {
        return (n, TokType::Integer);
    }
    if c == b'\'' || c == b'"' {
        let n = lex_quoted(s, p, c);
        if n > 0 {
            if c == b'\'' {
                return (n, TokType::SingleQuotedString);
            }
            return (n, TokType::DoubleQuotedString);
        }
    }
    if c == b'"' {
        let mut e = p + 1;
        while e < s.len() {
            if s[e..].starts_with(b"\"\"") {
                e += 2;
            } else if s[e] != b'"' {
                e += 1;
            } else {
                break;
            }
        }
        if at(e) == b'"' {
            return (e + 1 - p, TokType::DoctrineAnnotationString);
        }
    }
    if c == b'*' {
        return (1, TokType::Wildcard);
    }
    let mut e = p;
    while e < s.len() && !is_space(s[e]) && !s[e..].starts_with(b"*/") {
        e += 1;
    }
    (e - p, TokType::Other)
}

/// (?:[\\]?+[a-z_\x80-\xFF][0-9a-z_\x80-\xFF-]*+)++
fn lex_identifier(s: &[u8], p: usize) -> usize {
    let mut e = p;
    loop {
        let mut q = e;
        if q < s.len() && s[q] == b'\\' {
            q += 1;
        }
        if q >= s.len() || !is_name_start(s[q]) {
            return e - p;
        }
        q += 1;
        while q < s.len() && (is_name_char(s[q]) || s[q] == b'-') {
            q += 1;
        }
        e = q;
    }
}

/// The lookahead of "&" as TOKEN_REFERENCE.
fn is_reference(s: &[u8], mut p: usize) -> bool {
    while p < s.len() && is_space(s[p]) {
        p += 1;
    }
    if p >= s.len() {
        return false;
    }
    match s[p] {
        b',' | b'=' | b')' => true,
        _ if s[p..].starts_with(b"...") => true,
        b'$' => !(this_at(s, p) && (p + 5 >= s.len() || !is_name_char(s[p + 5]))),
        _ => false,
    }
}

/// \/\/[^\r\n]*(?=\n|\r|\*/)
fn lex_comment(s: &[u8], p: usize) -> usize {
    let mut e = p + 2;
    while e < s.len() && s[e] != b'\r' && s[e] != b'\n' {
        e += 1;
    }
    if e < s.len() {
        return e - p;
    }
    let mut k = e as isize - 2;
    while k >= p as isize + 2 {
        if s[k as usize..].starts_with(b"*/") {
            return k as usize - p;
        }
        k -= 1;
    }
    0
}

/// @(?:[a-z][a-z0-9-\\]+:)?[a-z][a-z0-9_\\-]*+
fn lex_tag(s: &[u8], p: usize) -> usize {
    let tail = |mut q: usize| -> usize {
        if q >= s.len() || !is_letter(s[q]) {
            return 0;
        }
        q += 1;
        while q < s.len()
            && (is_letter(s[q]) || is_digit(s[q]) || matches!(s[q], b'_' | b'\\' | b'-'))
        {
            q += 1;
        }
        q
    };
    if p + 1 < s.len() && is_letter(s[p + 1]) {
        let mut j = p + 2;
        while j < s.len() && (is_letter(s[j]) || is_digit(s[j]) || s[j] == b'-' || s[j] == b'\\') {
            j += 1;
        }
        if j > p + 2 && j < s.len() && s[j] == b':' {
            let e = tail(j + 1);
            if e > 0 {
                return e - p;
            }
        }
    }
    let e = tail(p + 1);
    if e > 0 {
        return e - p;
    }
    0
}

/// @[a-z_\\][a-z0-9_\:\\]*[a-z_][a-z0-9_]*
fn lex_doctrine_tag(s: &[u8], p: usize) -> usize {
    if p + 1 >= s.len() || !is_letter(s[p + 1]) && s[p + 1] != b'_' && s[p + 1] != b'\\' {
        return 0;
    }
    let mut j = p + 2;
    while j < s.len() && (is_letter(s[j]) || is_digit(s[j]) || matches!(s[j], b'_' | b':' | b'\\'))
    {
        j += 1;
    }
    let mut k = j - 1;
    while k >= p + 2 {
        if is_letter(s[k]) || s[k] == b'_' {
            let mut e = k + 1;
            while e < s.len() && (is_letter(s[e]) || is_digit(s[e]) || s[e] == b'_') {
                e += 1;
            }
            return e - p;
        }
        k -= 1;
    }
    0
}

/// A single or double quoted string on one line.
fn lex_quoted(s: &[u8], p: usize, q: u8) -> usize {
    let mut e = p + 1;
    while e < s.len() {
        if s[e] == b'\\' && e + 1 < s.len() && s[e + 1] != b'\r' && s[e + 1] != b'\n' {
            e += 2;
            continue;
        }
        if s[e] != q && s[e] != b'\r' && s[e] != b'\n' && s[e] != b'\\' {
            e += 1;
            continue;
        }
        break;
    }
    if e < s.len() && s[e] == q {
        return e + 1 - p;
    }
    0
}

/// [0-9]+(?:_[0-9]+)* with digits given by ok, from i; None when no digit.
fn digit_run(s: &[u8], mut i: usize, ok: impl Fn(u8) -> bool) -> Option<usize> {
    if i >= s.len() || !ok(s[i]) {
        return None;
    }
    while i < s.len() && ok(s[i]) {
        i += 1;
    }
    while i + 1 < s.len() && s[i] == b'_' && ok(s[i + 1]) {
        i += 1;
        while i < s.len() && ok(s[i]) {
            i += 1;
        }
    }
    Some(i)
}

/// [0-9]*(?:_[0-9]+)*
fn digit_run_opt(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && is_digit(s[i]) {
        i += 1;
    }
    while i + 1 < s.len() && s[i] == b'_' && is_digit(s[i + 1]) {
        i += 1;
        while i < s.len() && is_digit(s[i]) {
            i += 1;
        }
    }
    i
}

/// e[+\-]?[0-9]+(?:_[0-9]+)*
fn exponent(s: &[u8], i: usize) -> Option<usize> {
    if i >= s.len() || s[i] | 0x20 != b'e' {
        return None;
    }
    let j = i + 1 + sign(&s[i + 1..]);
    digit_run(s, j, is_digit)
}

fn sign(s: &[u8]) -> usize {
    usize::from(!s.is_empty() && (s[0] == b'+' || s[0] == b'-'))
}

/// pdFloatRe: the length of its match at the start of s, 0 for none.
fn match_float(s: &[u8]) -> usize {
    let b = sign(s);
    if let Some(i) = digit_run(s, b, is_digit)
        && i < s.len()
        && s[i] == b'.'
    {
        let j = digit_run_opt(s, i + 1);
        return exponent(s, j).unwrap_or(j);
    }
    let i = digit_run_opt(s, b);
    if i < s.len()
        && s[i] == b'.'
        && let Some(j) = digit_run(s, i + 1, is_digit)
    {
        return exponent(s, j).unwrap_or(j);
    }
    if let Some(i) = digit_run(s, b, is_digit)
        && let Some(e) = exponent(s, i)
    {
        return e;
    }
    0
}

/// pdIntRe: the length of its match at the start of s, 0 for none.
fn match_int(s: &[u8]) -> usize {
    let b = sign(s);
    if s.len() > b + 1 && s[b] == b'0' {
        let radix: Option<fn(u8) -> bool> = match s[b + 1] | 0x20 {
            b'b' => Some(|c| c == b'0' || c == b'1'),
            b'o' => Some(|c| (b'0'..=b'7').contains(&c)),
            b'x' => Some(|c: u8| c.is_ascii_hexdigit()),
            _ => None,
        };
        if let Some(ok) = radix
            && let Some(e) = digit_run(s, b + 2, ok)
        {
            return e;
        }
    }
    digit_run(s, b, is_digit).unwrap_or(0)
}

/// TokenIterator; comments only need skipping.
pub struct Iter {
    pub toks: Vec<Token>,
    pub i: usize,
    saves: Vec<usize>,
    skip_eol: bool,
    pub newline: String,
}

impl Iter {
    pub fn new(toks: Vec<Token>) -> Self {
        let mut it = Iter {
            toks,
            i: 0,
            saves: Vec::new(),
            skip_eol: false,
            newline: String::new(),
        };
        it.skip_irrelevant();
        it
    }

    fn skipped(&self, t: TokType) -> bool {
        t == TokType::HorizontalWs || self.skip_eol && t == TokType::PhpdocEol
    }

    fn skip_irrelevant(&mut self) {
        if self.i >= self.toks.len() {
            return;
        }
        while self.skipped(self.toks[self.i].t) {
            if self.i + 1 >= self.toks.len() {
                break;
            }
            self.i += 1;
        }
    }

    fn next(&mut self) {
        self.i += 1;
        self.skip_irrelevant();
    }

    fn cur(&self) -> &Token {
        &self.toks[self.i]
    }

    fn is(&self, t: TokType) -> bool {
        self.toks[self.i].t == t
    }

    fn is_any(&self, types: &[TokType]) -> bool {
        types.contains(&self.toks[self.i].t)
    }

    fn is_value(&self, v: &str) -> bool {
        self.toks[self.i].v == v
    }

    fn consume(&mut self, t: TokType) -> R<()> {
        if self.toks[self.i].t != t {
            return Err(ParseError);
        }
        if t == TokType::PhpdocEol && self.newline.is_empty() {
            self.detect_newline();
        }
        self.next();
        Ok(())
    }

    fn consume_value(&mut self, t: TokType, v: &str) -> R<()> {
        if self.toks[self.i].t != t || self.toks[self.i].v != v {
            return Err(ParseError);
        }
        self.next();
        Ok(())
    }

    fn try_consume(&mut self, t: TokType) -> bool {
        if self.toks[self.i].t != t {
            return false;
        }
        if t == TokType::PhpdocEol && self.newline.is_empty() {
            self.detect_newline();
        }
        self.next();
        true
    }

    fn try_consume_value(&mut self, v: &str) -> bool {
        if self.toks[self.i].v != v {
            return false;
        }
        self.next();
        true
    }

    fn detect_newline(&mut self) {
        let v = &self.toks[self.i].v;
        if v.starts_with("\r\n") {
            self.newline = "\r\n".to_string();
        } else if v.starts_with('\n') {
            self.newline = "\n".to_string();
        }
    }

    fn nl(&self) -> &str {
        if self.newline.is_empty() {
            "\n"
        } else {
            &self.newline
        }
    }

    fn skip_new_lines_and_comments(&mut self) {
        if self.cur().t == TokType::Comment {
            self.next();
        }
        if !self.is(TokType::PhpdocEol) {
            return;
        }
        loop {
            let found = self.try_consume(TokType::PhpdocEol);
            if self.cur().t == TokType::Comment {
                self.next();
            }
            if !found {
                return;
            }
        }
    }

    fn preceded_by_ws(&self) -> bool {
        self.i > 0 && self.toks[self.i - 1].t == TokType::HorizontalWs
    }

    fn skipped_ws(&self) -> String {
        if self.preceded_by_ws() {
            return self.toks[self.i - 1].v.clone();
        }
        String::new()
    }

    fn join_until(&mut self, types: &[TokType]) -> String {
        let mut b = String::new();
        while !self.is_any(types) {
            b.push_str(&self.toks[self.i].v);
            self.i += 1;
        }
        b
    }

    fn end_index_of_last_relevant(&self) -> Option<usize> {
        let mut e = self.i as isize - 1;
        while e >= 0 && self.skipped(self.toks[e as usize].t) {
            if e - 1 < 0 {
                break;
            }
            e -= 1;
        }
        usize::try_from(e).ok()
    }

    fn push(&mut self) {
        self.saves.push(self.i);
    }

    fn drop(&mut self) {
        self.saves.pop();
    }

    fn rollback(&mut self) {
        if let Some(i) = self.saves.pop() {
            self.i = i;
        }
    }
}

fn nf(id: NodeId) -> Field {
    Field::Node(Some(id))
}

fn of(id: Option<NodeId>) -> Field {
    Field::Node(id)
}

fn lf(ids: Vec<NodeId>) -> Field {
    Field::List(ids)
}

const DESCRIPTION_STOP: [TokType; 3] = [TokType::PhpdocEol, TokType::ClosePhpdoc, TokType::End];

struct Parser {
    it: Iter,
    tree: Tree,
}

/// PhpDocParser::parse of a doc comment, or None when it throws, with the
/// tokens and the newline its TokenIterator detects.
pub fn parse_with_newline(doc: &str) -> (Option<(Tree, NodeId)>, Vec<Token>, String) {
    let mut p = Parser {
        it: Iter::new(lex(doc)),
        tree: Tree::default(),
    };
    let root = p.parse();
    let Parser { it, tree } = p;
    (root.ok().map(|r| (tree, r)), it.toks, it.newline)
}

impl Parser {
    fn add(&mut self, kind: &'static str, fields: Vec<Field>) -> NodeId {
        self.tree.add(kind, fields)
    }

    fn kind(&self, id: NodeId) -> &'static str {
        self.tree.node(id).kind
    }

    fn enrich(&mut self, n: NodeId, start: usize) -> NodeId {
        let end = self.it.end_index_of_last_relevant();
        let node = self.tree.node_mut(n);
        node.start = Some(start);
        node.end = end;
        n
    }

    /// The tag kind of a PhpDocTagNode's value.
    fn value_kind(&self, tag: NodeId) -> &'static str {
        self.kind(self.tree.value(tag))
    }

    fn parse(&mut self) -> R<NodeId> {
        self.it.consume(TokType::OpenPhpdoc)?;
        self.it.try_consume(TokType::PhpdocEol);
        let mut children = Vec::new();
        if !self.it.is(TokType::ClosePhpdoc) {
            let mut last = self.parse_child();
            children.push(last);
            while !self.it.is(TokType::ClosePhpdoc) {
                if self.kind(last) == "PhpDocTagNode"
                    && matches!(
                        self.value_kind(last),
                        "DoctrineTagValueNode" | "GenericTagValueNode"
                    )
                {
                    self.it.try_consume(TokType::PhpdocEol);
                    if self.it.is(TokType::ClosePhpdoc) {
                        break;
                    }
                    last = self.parse_child();
                    children.push(last);
                    continue;
                }
                if !self.it.try_consume(TokType::PhpdocEol) {
                    break;
                }
                if self.it.is(TokType::ClosePhpdoc) {
                    break;
                }
                last = self.parse_child();
                children.push(last);
            }
        }
        if self.it.consume(TokType::ClosePhpdoc).is_err() {
            let start = self.it.i;
            let name = match children.last() {
                Some(&c) if self.kind(c) == "PhpDocTagNode" => self.tree.node(c).name.clone(),
                _ => String::new(),
            };
            let invalid = self.add("InvalidTagValueNode", Vec::new());
            let invalid = self.enrich(invalid, start);
            let tag = self.add("PhpDocTagNode", vec![nf(invalid)]);
            self.tree.node_mut(tag).name = name;
            self.it.i = self.it.toks.len() - 1;
            let tag = self.enrich(tag, start);
            let root = self.add("PhpDocNode", vec![lf(vec![tag])]);
            return Ok(self.enrich(root, 0));
        }
        let root = self.add("PhpDocNode", vec![lf(children)]);
        Ok(self.enrich(root, 0))
    }

    fn parse_child(&mut self) -> NodeId {
        let start = self.it.i;
        if self.it.is(TokType::PhpdocTag) {
            let tag = self.parse_tag();
            return self.enrich(tag, start);
        }
        if self.it.is(TokType::DoctrineTag) {
            let tag = self.it.cur().v.clone();
            self.it.next();
            let tag_start = self.it.i;
            self.it.push();
            let value = match self.parse_doctrine_tag_value(&tag) {
                Ok(v) => {
                    self.it.drop();
                    v
                }
                Err(_) => {
                    self.it.rollback();
                    self.parse_text();
                    self.add("InvalidTagValueNode", Vec::new())
                }
            };
            let value = self.enrich(value, tag_start);
            let n = self.add("PhpDocTagNode", vec![nf(value)]);
            self.tree.node_mut(n).name = tag;
            return self.enrich(n, start);
        }
        self.parse_text();
        let n = self.add("PhpDocTextNode", Vec::new());
        self.enrich(n, start)
    }

    fn trim_nl(&self, text: &str) -> String {
        let nl = self.it.nl().as_bytes();
        text.trim_end_matches(|c: char| c.is_ascii() && nl.contains(&(c as u8)))
            .to_string()
    }

    fn parse_text(&mut self) -> String {
        let mut text = String::new();
        let mut saved = false;
        loop {
            let tmp = self.it.skipped_ws() + &self.it.join_until(&DESCRIPTION_STOP);
            text += &tmp;
            if !self.it.is_any(&[TokType::PhpdocEol, TokType::ClosePhpdoc]) {
                break;
            }
            if !saved {
                self.it.push();
                saved = true;
            } else if !tmp.is_empty() {
                self.it.drop();
                self.it.push();
            }
            self.it.push();
            self.it.next();
            if self.it.is_any(&[
                TokType::PhpdocTag,
                TokType::DoctrineTag,
                TokType::ClosePhpdoc,
                TokType::End,
            ]) {
                self.it.rollback();
                break;
            }
            self.it.drop();
            text += self.it.nl();
        }
        if saved {
            self.it.rollback();
            text = self.trim_nl(&text);
        }
        trim_ws(&text)
    }

    fn parse_optional_description_after_doctrine_tag(&mut self) -> String {
        let mut text = String::new();
        let mut saved = false;
        loop {
            let tmp = self.it.skipped_ws()
                + &self.it.join_until(&[
                    TokType::PhpdocTag,
                    TokType::DoctrineTag,
                    TokType::PhpdocEol,
                    TokType::ClosePhpdoc,
                    TokType::End,
                ]);
            text += &tmp;
            if !self.it.is_any(&[TokType::PhpdocEol, TokType::ClosePhpdoc]) {
                if !self.it.preceded_by_ws() {
                    return trim_ws(&(text + &self.parse_text()));
                }
                if self.it.is(TokType::PhpdocTag) {
                    self.it.push();
                    let child = self.parse_child();
                    if self.kind(child) == "PhpDocTagNode" {
                        match self.value_kind(child) {
                            "GenericTagValueNode" | "DoctrineTagValueNode" => {
                                self.it.rollback();
                                break;
                            }
                            "InvalidTagValueNode" => {
                                self.it.rollback();
                                self.it.push();
                                self.it.next();
                                if self.it.is(TokType::OpenParentheses) {
                                    self.it.rollback();
                                    break;
                                }
                                self.it.rollback();
                                return trim_ws(&(text + &self.parse_text()));
                            }
                            _ => {}
                        }
                    }
                    self.it.rollback();
                    return trim_ws(&(text + &self.parse_text()));
                }
                break;
            }
            if !saved {
                self.it.push();
                saved = true;
            } else if !tmp.is_empty() {
                self.it.drop();
                self.it.push();
            }
            self.it.push();
            self.it.next();
            if self.it.is_any(&[
                TokType::PhpdocTag,
                TokType::DoctrineTag,
                TokType::ClosePhpdoc,
                TokType::End,
            ]) {
                self.it.rollback();
                break;
            }
            self.it.drop();
            text += self.it.nl();
        }
        if saved {
            self.it.rollback();
            text = self.trim_nl(&text);
        }
        trim_ws(&text)
    }

    fn parse_tag(&mut self) -> NodeId {
        let tag = self.it.cur().v.clone();
        self.it.next();
        let value = self.parse_tag_value(&tag);
        let n = self.add("PhpDocTagNode", vec![nf(value)]);
        self.tree.node_mut(n).name = tag;
        n
    }

    fn parse_tag_value(&mut self, tag: &str) -> NodeId {
        let start = self.it.i;
        self.it.push();
        let value = match self.parse_tag_value_body(tag) {
            Ok(v) => {
                self.it.drop();
                v
            }
            Err(_) => {
                self.it.rollback();
                self.parse_text();
                self.add("InvalidTagValueNode", Vec::new())
            }
        };
        self.enrich(value, start)
    }

    fn typed(&mut self, kind: &'static str, limit: bool) -> R<NodeId> {
        let t = self.parse_type()?;
        self.parse_optional_description(limit)?;
        Ok(self.add(kind, vec![nf(t)]))
    }

    fn parse_tag_value_body(&mut self, tag: &str) -> R<NodeId> {
        use TokType as T;
        match tag {
            "@param" | "@phpstan-param" | "@psalm-param" | "@phan-param" => {
                let mut t = None;
                if !self.it.is_any(&[T::Reference, T::Variadic, T::Variable]) {
                    t = Some(self.parse_type()?);
                }
                self.it.try_consume(T::Reference);
                self.it.try_consume(T::Variadic);
                let name = self.it.cur().v.clone();
                self.it.consume(T::Variable)?;
                self.parse_optional_description(false)?;
                if let Some(t) = t {
                    let n = self.add("ParamTagValueNode", vec![nf(t)]);
                    self.tree.node_mut(n).text = name;
                    return Ok(n);
                }
                Ok(self.add("TypelessParamTagValueNode", Vec::new()))
            }
            "@param-immediately-invoked-callable"
            | "@phpstan-param-immediately-invoked-callable"
            | "@param-later-invoked-callable"
            | "@phpstan-param-later-invoked-callable"
            | "@pure-unless-callable-is-impure"
            | "@phpstan-pure-unless-callable-is-impure"
            | "@pure-unless-parameter-passed"
            | "@phpstan-pure-unless-parameter-passed" => {
                self.it.consume(T::Variable)?;
                self.parse_optional_description(false)?;
                Ok(self.add("ParamCallableTagValueNode", Vec::new()))
            }
            "@param-closure-this"
            | "@phpstan-param-closure-this"
            | "@param-out"
            | "@phpstan-param-out"
            | "@psalm-param-out"
            | "@property"
            | "@property-read"
            | "@property-write"
            | "@phpstan-property"
            | "@phpstan-property-read"
            | "@phpstan-property-write"
            | "@psalm-property"
            | "@psalm-property-read"
            | "@psalm-property-write"
            | "@phan-property"
            | "@phan-property-read"
            | "@phan-property-write" => {
                let t = self.parse_type()?;
                self.it.consume(T::Variable)?;
                self.parse_optional_description(false)?;
                Ok(self.add("TypedVariableTagValueNode", vec![nf(t)]))
            }
            "@var" | "@phpstan-var" | "@psalm-var" | "@phan-var" => {
                let t = self.parse_type()?;
                let mut has_name = false;
                if self.it.is_any(&[T::Variable, T::ThisVariable]) {
                    has_name = true;
                    self.it.next();
                }
                self.parse_optional_description(!has_name)?;
                Ok(self.add("VarTagValueNode", vec![nf(t)]))
            }
            "@return" | "@phpstan-return" | "@psalm-return" | "@phan-return"
            | "@phan-real-return" => self.typed("ReturnTagValueNode", true),
            "@throws" | "@phpstan-throws" => self.typed("ThrowsTagValueNode", true),
            "@mixin" | "@phan-mixin" => self.typed("MixinTagValueNode", true),
            "@psalm-require-extends" | "@phpstan-require-extends" => {
                self.typed("RequireExtendsTagValueNode", true)
            }
            "@psalm-require-implements" | "@phpstan-require-implements" => {
                self.typed("RequireImplementsTagValueNode", true)
            }
            "@psalm-inheritors" | "@phpstan-sealed" => self.typed("SealedTagValueNode", true),
            "@phpstan-this-out" | "@phpstan-self-out" | "@psalm-this-out" | "@psalm-self-out" => {
                self.typed("SelfOutTagValueNode", true)
            }
            "@deprecated" => {
                self.parse_optional_description(false)?;
                Ok(self.add("DeprecatedTagValueNode", Vec::new()))
            }
            "@method" | "@phpstan-method" | "@psalm-method" | "@phan-method" => {
                self.parse_method_tag_value()
            }
            "@template"
            | "@phpstan-template"
            | "@psalm-template"
            | "@phan-template"
            | "@template-covariant"
            | "@phpstan-template-covariant"
            | "@psalm-template-covariant"
            | "@template-contravariant"
            | "@phpstan-template-contravariant"
            | "@psalm-template-contravariant" => self.parse_template_tag_value(true),
            "@extends"
            | "@phpstan-extends"
            | "@phan-extends"
            | "@phan-inherits"
            | "@template-extends"
            | "@implements"
            | "@phpstan-implements"
            | "@template-implements"
            | "@use"
            | "@phpstan-use"
            | "@template-use" => {
                let start = self.it.i;
                let base = self.tree.ident(&self.it.cur().v.clone());
                self.it.consume(T::Identifier)?;
                let base = self.enrich(base, start);
                let t = self.parse_generic(base)?;
                self.parse_optional_description(true)?;
                Ok(self.add("ExtendsTagValueNode", vec![nf(t)]))
            }
            "@phpstan-type" | "@psalm-type" | "@phan-type" => {
                let alias = self.it.cur().v.clone();
                self.it.consume(T::Identifier)?;
                self.it.try_consume(T::Equal);
                let start = self.it.i;
                let parsed = (|| -> R<NodeId> {
                    let t = self.parse_type()?;
                    if !self.it.is(T::ClosePhpdoc) && !self.it.is(T::PhpdocEol) {
                        return Err(ParseError);
                    }
                    Ok(t)
                })();
                let t = match parsed {
                    Ok(t) => t,
                    Err(_) => {
                        self.parse_optional_description(false)?;
                        let n = self.add("InvalidTypeNode", Vec::new());
                        self.enrich(n, start)
                    }
                };
                let n = self.add("TypeAliasTagValueNode", vec![nf(t)]);
                self.tree.node_mut(n).name = alias;
                Ok(n)
            }
            "@phpstan-import-type" | "@psalm-import-type" => {
                let imported = self.it.cur().v.clone();
                self.it.consume(T::Identifier)?;
                self.it.consume_value(T::Identifier, "from")?;
                let start = self.it.i;
                let from = self.tree.ident(&self.it.cur().v.clone());
                self.it.consume(T::Identifier)?;
                self.enrich(from, start);
                let n = self.add("TypeAliasImportTagValueNode", vec![nf(from)]);
                self.tree.node_mut(n).name = imported;
                if self.it.try_consume_value("as") {
                    self.tree.node_mut(n).imported_as = self.it.cur().v.clone();
                    self.it.consume(T::Identifier)?;
                }
                Ok(n)
            }
            "@phpstan-assert"
            | "@phpstan-assert-if-true"
            | "@phpstan-assert-if-false"
            | "@psalm-assert"
            | "@psalm-assert-if-true"
            | "@psalm-assert-if-false"
            | "@phan-assert"
            | "@phan-assert-if-true"
            | "@phan-assert-if-false" => {
                self.it.try_consume(T::Negated);
                self.it.try_consume(T::Equal);
                let t = self.parse_type()?;
                if self.it.is(T::ThisVariable) {
                    self.it.next();
                } else {
                    self.it.consume(T::Variable)?;
                }
                if self.it.is(T::Arrow) {
                    self.it.consume(T::Arrow)?;
                    self.it.consume(T::Identifier)?;
                    if self.it.try_consume(T::OpenParentheses) {
                        self.it.consume(T::CloseParentheses)?;
                    }
                }
                self.parse_optional_description(false)?;
                Ok(self.add("AssertTagValueNode", vec![nf(t)]))
            }
            _ => {
                if self.it.is(T::OpenParentheses) {
                    return self.parse_doctrine_tag_value(tag);
                }
                self.parse_optional_description_after_doctrine_tag();
                Ok(self.add("GenericTagValueNode", Vec::new()))
            }
        }
    }

    fn parse_doctrine_tag_value(&mut self, tag: &str) -> R<NodeId> {
        let start = self.it.i;
        let args = self.parse_doctrine_arguments(false)?;
        let annotation = self.add("DoctrineAnnotation", vec![lf(args)]);
        self.tree.node_mut(annotation).name = tag.to_string();
        self.enrich(annotation, start);
        self.parse_optional_description_after_doctrine_tag();
        Ok(self.add("DoctrineTagValueNode", vec![nf(annotation)]))
    }

    fn parse_doctrine_arguments(&mut self, deep: bool) -> R<Vec<NodeId>> {
        if !self.it.is(TokType::OpenParentheses) {
            return Ok(Vec::new());
        }
        if !deep {
            self.it.skip_eol = true;
        }
        let mut args = Vec::new();
        let ok = (|| -> R<()> {
            self.it.consume(TokType::OpenParentheses)?;
            while !self.it.is(TokType::CloseParentheses) {
                args.push(self.parse_doctrine_argument()?);
                if !self.it.try_consume(TokType::Comma) {
                    break;
                }
            }
            Ok(())
        })();
        if !deep {
            self.it.skip_eol = false;
        }
        ok?;
        self.it.consume(TokType::CloseParentheses)?;
        Ok(args)
    }

    fn parse_doctrine_argument(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        if !self.it.is_any(&[
            T::Identifier,
            T::DoubleQuotedString,
            T::DoctrineAnnotationString,
        ]) {
            let v = self.parse_doctrine_argument_value()?;
            let n = self.add("DoctrineArgument", vec![of(None), nf(v)]);
            return Ok(self.enrich(n, start));
        }
        self.it.push();
        let keyed = (|| -> R<NodeId> {
            let is_identifier = self.it.is(T::Identifier);
            let value = self.it.cur().v.clone();
            self.it.next();
            if !is_identifier {
                self.parse_doctrine_string();
            }
            let key = self.tree.ident(&value);
            let key = self.enrich(key, start);
            self.it.consume(T::Equal)?;
            let v = self.parse_doctrine_argument_value()?;
            Ok(self.add("DoctrineArgument", vec![nf(key), nf(v)]))
        })();
        if let Ok(n) = keyed {
            self.it.drop();
            return Ok(self.enrich(n, start));
        }
        self.it.rollback();
        let v = self.parse_doctrine_argument_value()?;
        let n = self.add("DoctrineArgument", vec![of(None), nf(v)]);
        Ok(self.enrich(n, start))
    }

    fn parse_doctrine_argument_value(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        if self.it.is_any(&[T::PhpdocTag, T::DoctrineTag]) {
            let name = self.it.cur().v.clone();
            self.it.next();
            let args = self.parse_doctrine_arguments(true)?;
            let n = self.add("DoctrineAnnotation", vec![lf(args)]);
            self.tree.node_mut(n).name = name;
            return Ok(self.enrich(n, start));
        }
        if self.it.try_consume(T::OpenCurlyBracket) {
            let mut items = Vec::new();
            while !self.it.is(T::CloseCurlyBracket) {
                items.push(self.parse_doctrine_array_item()?);
                if !self.it.try_consume(T::Comma) {
                    break;
                }
            }
            self.it.consume(T::CloseCurlyBracket)?;
            let n = self.add("DoctrineArray", vec![lf(items)]);
            return Ok(self.enrich(n, start));
        }
        let value = self.it.cur().v.clone();
        self.it.push();
        if self.it.try_consume(T::Identifier) {
            let identifier = self.tree.ident(&value);
            let identifier = self.enrich(identifier, start);
            if !self.it.is(T::DoubleColon) {
                self.it.drop();
                return Ok(identifier);
            }
            self.it.rollback();
        } else {
            self.it.drop();
        }
        let expr = self.parse_const_expr(true)?;
        if self.kind(expr) == "ConstExprArrayNode" {
            return Err(ParseError);
        }
        Ok(expr)
    }

    fn parse_doctrine_array_item(&mut self) -> R<NodeId> {
        let start = self.it.i;
        self.it.push();
        let keyed = (|| -> R<NodeId> {
            let key = self.parse_doctrine_array_key()?;
            if !self.it.try_consume(TokType::Equal) && !self.it.try_consume(TokType::Colon) {
                self.it.consume(TokType::Equal)?;
            }
            let v = self.parse_doctrine_argument_value()?;
            Ok(self.add("DoctrineArrayItem", vec![nf(key), nf(v)]))
        })();
        if let Ok(n) = keyed {
            self.it.drop();
            return Ok(self.enrich(n, start));
        }
        self.it.rollback();
        let v = self.parse_doctrine_argument_value()?;
        let n = self.add("DoctrineArrayItem", vec![of(None), nf(v)]);
        Ok(self.enrich(n, start))
    }

    fn parse_doctrine_array_key(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        let key = if self.it.is(T::Integer) {
            let k = self.add("ConstExprIntegerNode", Vec::new());
            self.it.next();
            k
        } else if self.it.is(T::DoctrineAnnotationString) {
            self.it.next();
            self.parse_doctrine_string();
            self.add("DoctrineConstExprStringNode", Vec::new())
        } else if self.it.is(T::SingleQuotedString) {
            let k = self.add("ConstExprStringNode", Vec::new());
            self.it.next();
            k
        } else if self.it.is(T::DoubleQuotedString) {
            self.it.next();
            self.parse_doctrine_string();
            self.add("DoctrineConstExprStringNode", Vec::new())
        } else {
            let value = self.it.cur().v.clone();
            self.it.push();
            if !self.it.try_consume(T::Identifier) {
                self.it.drop();
                return Err(ParseError);
            }
            if !self.it.is(T::DoubleColon) {
                self.it.drop();
                let id = self.tree.ident(&value);
                return Ok(self.enrich(id, start));
            }
            self.it.rollback();
            let expr = self.parse_const_expr(true)?;
            if self.kind(expr) != "ConstFetchNode" {
                return Err(ParseError);
            }
            return Ok(expr);
        };
        Ok(self.enrich(key, start))
    }

    fn parse_doctrine_string(&mut self) {
        while self.it.is_any(&[
            TokType::DoubleQuotedString,
            TokType::DoctrineAnnotationString,
        ]) {
            self.it.next();
        }
    }

    fn parse_method_tag_value(&mut self) -> R<NodeId> {
        use TokType as T;
        let first = self.parse_type()?;
        let mut is_static = false;
        let mut second = first;
        if self.kind(first) == "IdentifierTypeNode" && self.tree.node(first).name == "static" {
            is_static = true;
            second = self.parse_type()?;
        }
        let mut return_type = None;
        if self.it.is(T::Identifier) {
            return_type = Some(second);
            self.it.next();
        } else if self.kind(second) == "IdentifierTypeNode" {
            if is_static {
                return_type = Some(first);
            }
        } else {
            return Err(ParseError);
        }
        let mut templates = Vec::new();
        if self.it.try_consume(T::OpenAngleBracket) {
            loop {
                let start = self.it.i;
                let t = self.parse_template_tag_value(false)?;
                templates.push(self.enrich(t, start));
                if !self.it.try_consume(T::Comma) {
                    break;
                }
            }
            self.it.consume(T::CloseAngleBracket)?;
        }
        let mut params = Vec::new();
        self.it.consume(T::OpenParentheses)?;
        if !self.it.is(T::CloseParentheses) {
            params.push(self.parse_method_tag_value_parameter()?);
            while self.it.try_consume(T::Comma) {
                params.push(self.parse_method_tag_value_parameter()?);
            }
        }
        self.it.consume(T::CloseParentheses)?;
        self.parse_optional_description(false)?;
        Ok(self.add(
            "MethodTagValueNode",
            vec![of(return_type), lf(templates), lf(params)],
        ))
    }

    fn parse_method_tag_value_parameter(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        let mut t = None;
        let mut def = None;
        if self
            .it
            .is_any(&[T::Identifier, T::OpenParentheses, T::Nullable])
        {
            t = Some(self.parse_type()?);
        }
        self.it.try_consume(T::Reference);
        self.it.try_consume(T::Variadic);
        self.it.consume(T::Variable)?;
        if self.it.try_consume(T::Equal) {
            def = Some(self.parse_const_expr(false)?);
        }
        let n = self.add("MethodTagValueParameterNode", vec![of(t), of(def)]);
        Ok(self.enrich(n, start))
    }

    fn parse_optional_description(&mut self, limit_start_token: bool) -> R<()> {
        if limit_start_token {
            if self.it.is(TokType::Union) || self.it.is(TokType::Intersection) {
                self.it.consume(TokType::Other)?;
            }
            if !self.it.is_any(&DESCRIPTION_STOP) && !self.it.preceded_by_ws() {
                self.it.consume(TokType::HorizontalWs)?;
            }
        }
        self.parse_text();
        Ok(())
    }

    // TypeParser

    fn parse_type(&mut self) -> R<NodeId> {
        let start = self.it.i;
        let mut t;
        if self.it.is(TokType::Nullable) {
            t = self.parse_nullable()?;
        } else {
            t = self.parse_atomic()?;
            self.it.push();
            self.it.skip_new_lines_and_comments();
            if let Ok(Some(e)) = self.union_or_intersection(t) {
                t = e;
                self.it.drop();
            } else {
                self.it.rollback();
                if let Some(e) = self.union_or_intersection(t)? {
                    t = e;
                }
            }
        }
        Ok(self.enrich(t, start))
    }

    fn union_or_intersection(&mut self, t: NodeId) -> R<Option<NodeId>> {
        if self.it.is(TokType::Union) {
            return self
                .parse_list(t, TokType::Union, "UnionTypeNode")
                .map(Some);
        }
        if self.it.is(TokType::Intersection) {
            return self
                .parse_list(t, TokType::Intersection, "IntersectionTypeNode")
                .map(Some);
        }
        Ok(None)
    }

    /// parseUnion and parseIntersection.
    fn parse_list(&mut self, t: NodeId, sep: TokType, kind: &'static str) -> R<NodeId> {
        let mut types = vec![t];
        while self.it.try_consume(sep) {
            types.push(self.parse_atomic()?);
            self.it.push();
            self.it.skip_new_lines_and_comments();
            if !self.it.is(sep) {
                self.it.rollback();
                break;
            }
            self.it.drop();
        }
        Ok(self.add(kind, vec![lf(types)]))
    }

    /// subParseUnion and subParseIntersection.
    fn sub_parse_list(&mut self, t: NodeId, sep: TokType, kind: &'static str) -> R<NodeId> {
        let mut types = vec![t];
        while self.it.try_consume(sep) {
            self.it.skip_new_lines_and_comments();
            types.push(self.parse_atomic()?);
            self.it.skip_new_lines_and_comments();
        }
        Ok(self.add(kind, vec![lf(types)]))
    }

    fn sub_parse(&mut self) -> R<NodeId> {
        let start = self.it.i;
        let mut t;
        if self.it.is(TokType::Nullable) {
            t = self.parse_nullable()?;
        } else if self.it.is(TokType::Variable) {
            t = self.parse_conditional(None)?;
        } else {
            t = self.parse_atomic()?;
            if self.it.is_value("is") {
                t = self.parse_conditional(Some(t))?;
            } else {
                self.it.skip_new_lines_and_comments();
                if self.it.is(TokType::Union) {
                    t = self.sub_parse_list(t, TokType::Union, "UnionTypeNode")?;
                } else if self.it.is(TokType::Intersection) {
                    t = self.sub_parse_list(t, TokType::Intersection, "IntersectionTypeNode")?;
                }
            }
        }
        Ok(self.enrich(t, start))
    }

    fn maybe_array_or_offset(&mut self, t: NodeId) -> NodeId {
        if self.it.is(TokType::OpenSquareBracket) {
            return self.try_parse_array_or_offset_access(t);
        }
        t
    }

    fn parse_shape(&mut self, name: &str) -> R<NodeId> {
        if name == "object" {
            return self.parse_object_shape();
        }
        self.parse_array_shape(name)
    }

    fn parse_atomic(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        if self.it.try_consume(T::OpenParentheses) {
            self.it.skip_new_lines_and_comments();
            let t = self.sub_parse()?;
            self.it.skip_new_lines_and_comments();
            self.it.consume(T::CloseParentheses)?;
            let t = self.maybe_array_or_offset(t);
            return Ok(self.enrich(t, start));
        }
        if self.it.try_consume(T::ThisVariable) {
            let t = self.add("ThisTypeNode", Vec::new());
            let t = self.enrich(t, start);
            let t = self.maybe_array_or_offset(t);
            return Ok(self.enrich(t, start));
        }
        let value = self.it.cur().v.clone();
        self.it.push();
        if self.it.try_consume(T::Identifier) {
            let t = self.tree.ident(&value);
            let mut t = self.enrich(t, start);
            if !self.it.is(T::DoubleColon) {
                self.it.drop();
                if self.it.is(T::OpenAngleBracket) {
                    self.it.push();
                    let is_html = self.is_html()?;
                    self.it.rollback();
                    if is_html {
                        return Ok(t);
                    }
                    let orig = t;
                    t = self.try_parse_callable(t, true);
                    if t == orig {
                        t = self.parse_generic(t)?;
                        t = self.maybe_array_or_offset(t);
                    }
                } else if self.it.is(T::OpenParentheses) {
                    t = self.try_parse_callable(t, false);
                } else if self.it.is(T::OpenSquareBracket) {
                    t = self.try_parse_array_or_offset_access(t);
                } else if is_shape_kind(&value)
                    && self.it.is(T::OpenCurlyBracket)
                    && !self.it.preceded_by_ws()
                {
                    t = self.parse_shape(&value)?;
                    if self.it.is(T::OpenSquareBracket) {
                        let e = self.enrich(t, start);
                        t = self.try_parse_array_or_offset_access(e);
                    }
                }
                return Ok(self.enrich(t, start));
            }
            self.it.rollback();
        } else {
            self.it.drop();
        }
        let expr = self.parse_const_expr(false)?;
        if self.kind(expr) == "ConstExprArrayNode" {
            return Err(ParseError);
        }
        let t = self.add("ConstTypeNode", vec![nf(expr)]);
        let t = self.enrich(t, start);
        Ok(self.maybe_array_or_offset(t))
    }

    fn parse_conditional(&mut self, subject: Option<NodeId>) -> R<NodeId> {
        use TokType as T;
        let mut param = String::new();
        if subject.is_none() {
            param = self.it.cur().v.clone();
            self.it.consume(T::Variable)?;
            self.it.consume_value(T::Identifier, "is")?;
        } else {
            self.it.consume(T::Identifier)?;
        }
        let mut flags = 0;
        if self.it.is_value("not") {
            flags = NEGATED;
            self.it.consume(T::Identifier)?;
        }
        let target = self.parse_type()?;
        self.it.skip_new_lines_and_comments();
        self.it.consume(T::Nullable)?;
        self.it.skip_new_lines_and_comments();
        let if_type = self.parse_type()?;
        self.it.skip_new_lines_and_comments();
        self.it.consume(T::Colon)?;
        self.it.skip_new_lines_and_comments();
        let else_type = self.sub_parse()?;
        let n = match subject {
            None => {
                let n = self.add(
                    "ConditionalTypeForParameterNode",
                    vec![nf(target), nf(if_type), nf(else_type)],
                );
                self.tree.node_mut(n).text = param;
                n
            }
            Some(s) => self.add(
                "ConditionalTypeNode",
                vec![nf(s), nf(target), nf(if_type), nf(else_type)],
            ),
        };
        self.tree.node_mut(n).flags = flags;
        Ok(n)
    }

    fn parse_nullable(&mut self) -> R<NodeId> {
        self.it.consume(TokType::Nullable)?;
        let t = self.parse_atomic()?;
        Ok(self.add("NullableTypeNode", vec![nf(t)]))
    }

    fn is_html(&mut self) -> R<bool> {
        self.it.consume(TokType::OpenAngleBracket)?;
        if !self.it.is(TokType::Identifier) {
            return Ok(false);
        }
        let name = self.it.cur().v.clone();
        self.it.next();
        if !self.it.try_consume(TokType::CloseAngleBracket) {
            return Ok(false);
        }
        if !self.has_end_tag_candidate_ahead(&name) {
            return Ok(false);
        }
        let end_tag = format!("</{name}>");
        let close = format!("/{name}>");
        while !self.it.is(TokType::End) {
            if self.it.try_consume(TokType::OpenAngleBracket) && self.it.cur().v.contains(&close)
                || self.it.cur().v.ends_with(&end_tag)
            {
                return Ok(true);
            }
            self.it.next();
        }
        Ok(false)
    }

    fn has_end_tag_candidate_ahead(&self, name: &str) -> bool {
        let mut last = None;
        for (i, t) in self.it.toks.iter().enumerate() {
            if !t.v.contains('/') {
                continue;
            }
            if end_tag_names(&t.v).contains(&name) {
                last = Some(i);
            }
        }
        last.is_some_and(|l| l >= self.it.i)
    }

    fn parse_generic(&mut self, base: NodeId) -> R<NodeId> {
        self.it.consume(TokType::OpenAngleBracket)?;
        self.it.skip_new_lines_and_comments();
        let mut types = Vec::new();
        let mut variances = Vec::new();
        let mut first = true;
        while first || self.it.try_consume(TokType::Comma) {
            self.it.skip_new_lines_and_comments();
            if !first && self.it.is(TokType::CloseAngleBracket) {
                break;
            }
            first = false;
            let (t, variance) = self.parse_generic_type_argument()?;
            types.push(t);
            variances.push(variance.to_string());
            self.it.skip_new_lines_and_comments();
        }
        let t = self.add("GenericTypeNode", vec![nf(base), lf(types)]);
        self.tree.node_mut(t).variances = variances;
        if let Some(s) = self.tree.node(base).start {
            self.enrich(t, s);
        }
        self.it.consume(TokType::CloseAngleBracket)?;
        Ok(t)
    }

    fn parse_generic_type_argument(&mut self) -> R<(NodeId, &'static str)> {
        let start = self.it.i;
        if self.it.try_consume(TokType::Wildcard) {
            let id = self.tree.ident("mixed");
            return Ok((self.enrich(id, start), "bivariant"));
        }
        let mut variance = "invariant";
        if self.it.try_consume_value("contravariant") {
            variance = "contravariant";
        } else if self.it.try_consume_value("covariant") {
            variance = "covariant";
        }
        Ok((self.parse_type()?, variance))
    }

    fn parse_template_tag_value(&mut self, description: bool) -> R<NodeId> {
        let name = self.it.cur().v.clone();
        self.it.consume(TokType::Identifier)?;
        let (mut bound, mut lower, mut def) = (None, None, None);
        if self.it.try_consume_value("of") || self.it.try_consume_value("as") {
            bound = Some(self.parse_type()?);
        }
        if self.it.try_consume_value("super") {
            lower = Some(self.parse_type()?);
        }
        if self.it.try_consume_value("=") {
            def = Some(self.parse_type()?);
        }
        if description {
            self.parse_optional_description(true)?;
        }
        let n = self.add("TemplateTagValueNode", vec![of(bound), of(def), of(lower)]);
        self.tree.node_mut(n).name = name;
        Ok(n)
    }

    fn try_parse_callable(&mut self, identifier: NodeId, has_template: bool) -> NodeId {
        self.it.push();
        match self.parse_callable(identifier, has_template) {
            Ok(t) => {
                self.it.drop();
                t
            }
            Err(_) => {
                self.it.rollback();
                identifier
            }
        }
    }

    fn parse_callable(&mut self, identifier: NodeId, has_template: bool) -> R<NodeId> {
        use TokType as T;
        let mut templates = Vec::new();
        if has_template {
            self.it.consume(T::OpenAngleBracket)?;
            let mut first = true;
            while first || self.it.try_consume(T::Comma) {
                self.it.skip_new_lines_and_comments();
                if !first && self.it.is(T::CloseAngleBracket) {
                    break;
                }
                first = false;
                let start = self.it.i;
                let t = self.parse_template_tag_value(false)?;
                templates.push(self.enrich(t, start));
                self.it.skip_new_lines_and_comments();
            }
            self.it.consume(T::CloseAngleBracket)?;
        }
        self.it.consume(T::OpenParentheses)?;
        self.it.skip_new_lines_and_comments();
        let mut params = Vec::new();
        if !self.it.is(T::CloseParentheses) {
            params.push(self.parse_callable_parameter()?);
            self.it.skip_new_lines_and_comments();
            while self.it.try_consume(T::Comma) {
                self.it.skip_new_lines_and_comments();
                if self.it.is(T::CloseParentheses) {
                    break;
                }
                params.push(self.parse_callable_parameter()?);
                self.it.skip_new_lines_and_comments();
            }
        }
        self.it.consume(T::CloseParentheses)?;
        self.it.consume(T::Colon)?;
        let start = self.it.i;
        let ret = self.parse_callable_return_type()?;
        let ret = self.enrich(ret, start);
        Ok(self.add(
            "CallableTypeNode",
            vec![nf(identifier), lf(templates), lf(params), nf(ret)],
        ))
    }

    fn parse_callable_parameter(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        let t = self.parse_type()?;
        let n = self.add("CallableTypeParameterNode", vec![nf(t)]);
        if self.it.try_consume(T::Reference) {
            self.tree.node_mut(n).flags |= REFERENCE;
        }
        if self.it.try_consume(T::Variadic) {
            self.tree.node_mut(n).flags |= VARIADIC;
        }
        if self.it.is(T::Variable) {
            self.tree.node_mut(n).text = self.it.cur().v.clone();
            self.it.consume(T::Variable)?;
        }
        if self.it.try_consume(T::Equal) {
            self.tree.node_mut(n).flags |= OPTIONAL;
        }
        Ok(self.enrich(n, start))
    }

    fn parse_callable_return_type(&mut self) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        if self.it.is(T::Nullable) {
            return self.parse_nullable();
        }
        if self.it.try_consume(T::OpenParentheses) {
            let t = self.sub_parse()?;
            self.it.consume(T::CloseParentheses)?;
            return Ok(self.maybe_array_or_offset(t));
        }
        if self.it.try_consume(T::ThisVariable) {
            let t = self.add("ThisTypeNode", Vec::new());
            if self.it.is(T::OpenSquareBracket) {
                let e = self.enrich(t, start);
                return Ok(self.try_parse_array_or_offset_access(e));
            }
            return Ok(t);
        }
        let value = self.it.cur().v.clone();
        self.it.push();
        if self.it.try_consume(T::Identifier) {
            let mut t = self.tree.ident(&value);
            if !self.it.is(T::DoubleColon) {
                // the save point stays on the stack, as upstream leaves it there
                if self.it.is(T::OpenAngleBracket) {
                    let e = self.enrich(t, start);
                    t = self.parse_generic(e)?;
                    if self.it.is(T::OpenSquareBracket) {
                        let e = self.enrich(t, start);
                        t = self.try_parse_array_or_offset_access(e);
                    }
                } else if self.it.is(T::OpenSquareBracket) {
                    let e = self.enrich(t, start);
                    t = self.try_parse_array_or_offset_access(e);
                } else if is_shape_kind(&value)
                    && self.it.is(T::OpenCurlyBracket)
                    && !self.it.preceded_by_ws()
                {
                    if value != "object" {
                        self.enrich(t, start);
                    }
                    t = self.parse_shape(&value)?;
                    if self.it.is(T::OpenSquareBracket) {
                        let e = self.enrich(t, start);
                        t = self.try_parse_array_or_offset_access(e);
                    }
                }
                return Ok(t);
            }
            self.it.rollback();
        } else {
            self.it.drop();
        }
        let expr = self.parse_const_expr(false)?;
        if self.kind(expr) == "ConstExprArrayNode" {
            return Err(ParseError);
        }
        let t = self.add("ConstTypeNode", vec![nf(expr)]);
        let t = self.enrich(t, start);
        Ok(self.maybe_array_or_offset(t))
    }

    fn try_parse_array_or_offset_access(&mut self, t: NodeId) -> NodeId {
        let start = self.tree.node(t).start;
        let mut t = t;
        let r = (|| -> R<()> {
            while self.it.is(TokType::OpenSquareBracket) {
                self.it.push();
                let can_be_offset = !self.it.preceded_by_ws();
                self.it.consume(TokType::OpenSquareBracket)?;
                if can_be_offset && !self.it.is(TokType::CloseSquareBracket) {
                    let offset = self.parse_type()?;
                    self.it.consume(TokType::CloseSquareBracket)?;
                    self.it.drop();
                    t = self.add("OffsetAccessTypeNode", vec![nf(t), nf(offset)]);
                } else {
                    self.it.consume(TokType::CloseSquareBracket)?;
                    self.it.drop();
                    t = self.add("ArrayTypeNode", vec![nf(t)]);
                }
                if let Some(s) = start {
                    self.enrich(t, s);
                }
            }
            Ok(())
        })();
        if r.is_err() {
            self.it.rollback();
        }
        t
    }

    fn parse_array_shape(&mut self, kind: &str) -> R<NodeId> {
        use TokType as T;
        self.it.consume(T::OpenCurlyBracket)?;
        let mut items = Vec::new();
        let mut unsealed = None;
        let mut sealed = true;
        loop {
            self.it.skip_new_lines_and_comments();
            if self.it.try_consume(T::CloseCurlyBracket) {
                let n = self.add("ArrayShapeNode", vec![lf(items), of(None)]);
                self.tree.node_mut(n).text = kind.to_string();
                return Ok(n);
            }
            if self.it.try_consume(T::Variadic) {
                sealed = false;
                self.it.skip_new_lines_and_comments();
                if self.it.is(T::OpenAngleBracket) {
                    unsealed = Some(self.parse_unsealed_type(kind == "array")?);
                    self.it.skip_new_lines_and_comments();
                }
                self.it.try_consume(T::Comma);
                break;
            }
            items.push(self.parse_shape_item(true)?);
            self.it.skip_new_lines_and_comments();
            let done = !self.it.try_consume(T::Comma);
            if self.it.cur().t == T::Comment {
                self.it.next();
            }
            if done {
                break;
            }
        }
        self.it.skip_new_lines_and_comments();
        self.it.consume(T::CloseCurlyBracket)?;
        let n = self.add("ArrayShapeNode", vec![lf(items), of(unsealed)]);
        self.tree.node_mut(n).text = kind.to_string();
        if !sealed {
            self.tree.node_mut(n).flags = UNSEALED;
        }
        Ok(n)
    }

    fn parse_unsealed_type(&mut self, with_key: bool) -> R<NodeId> {
        let start = self.it.i;
        self.it.consume(TokType::OpenAngleBracket)?;
        self.it.skip_new_lines_and_comments();
        let mut value = self.parse_type()?;
        self.it.skip_new_lines_and_comments();
        let mut key = None;
        if with_key && self.it.try_consume(TokType::Comma) {
            self.it.skip_new_lines_and_comments();
            key = Some(value);
            value = self.parse_type()?;
            self.it.skip_new_lines_and_comments();
        }
        self.it.consume(TokType::CloseAngleBracket)?;
        let n = self.add("ArrayShapeUnsealedTypeNode", vec![nf(value), of(key)]);
        Ok(self.enrich(n, start))
    }

    fn keyed_shape_item(&mut self, kind: &'static str, array: bool) -> R<NodeId> {
        let key = self.parse_shape_key(array)?;
        let optional = self.it.try_consume(TokType::Nullable);
        self.it.consume(TokType::Colon)?;
        let t = self.parse_type()?;
        let n = self.add(kind, vec![nf(key), nf(t)]);
        if optional {
            self.tree.node_mut(n).flags = OPTIONAL;
        }
        Ok(n)
    }

    /// parseArrayShapeItem, or parseObjectShapeItem when array is false.
    fn parse_shape_item(&mut self, array: bool) -> R<NodeId> {
        let start = self.it.i;
        self.it.skip_new_lines_and_comments();
        if !array {
            let n = self.keyed_shape_item("ObjectShapeItemNode", false)?;
            return Ok(self.enrich(n, start));
        }
        self.it.push();
        if let Ok(n) = self.keyed_shape_item("ArrayShapeItemNode", true) {
            self.it.drop();
            return Ok(self.enrich(n, start));
        }
        self.it.rollback();
        let t = self.parse_type()?;
        let n = self.add("ArrayShapeItemNode", vec![of(None), nf(t)]);
        Ok(self.enrich(n, start))
    }

    fn parse_shape_key(&mut self, array: bool) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        let key;
        if array && self.it.is(T::Integer) {
            key = self.add("ConstExprIntegerNode", Vec::new());
            self.tree.node_mut(key).text = self.it.cur().v.replace('_', "");
            self.it.next();
        } else if self
            .it
            .is_any(&[T::SingleQuotedString, T::DoubleQuotedString])
        {
            key = self.add("ConstExprStringNode", Vec::new());
            self.tree.node_mut(key).text = string_text(self.it.cur());
            self.it.next();
        } else {
            let identifier = self.it.cur().v.clone();
            self.it.consume(T::Identifier)?;
            let mut k = self.tree.ident(&identifier);
            if array && self.it.try_consume(T::DoubleColon) {
                k = self.add("ConstFetchNode", Vec::new());
                let name = self.it.cur().v.clone();
                let node = self.tree.node_mut(k);
                node.class_name = identifier;
                node.name = name;
                self.it.consume(T::Identifier)?;
            }
            key = k;
        }
        Ok(self.enrich(key, start))
    }

    fn parse_object_shape(&mut self) -> R<NodeId> {
        self.it.consume(TokType::OpenCurlyBracket)?;
        let mut items = Vec::new();
        loop {
            self.it.skip_new_lines_and_comments();
            if self.it.try_consume(TokType::CloseCurlyBracket) {
                return Ok(self.add("ObjectShapeNode", vec![lf(items)]));
            }
            items.push(self.parse_shape_item(false)?);
            self.it.skip_new_lines_and_comments();
            if !self.it.try_consume(TokType::Comma) {
                break;
            }
        }
        self.it.skip_new_lines_and_comments();
        self.it.consume(TokType::CloseCurlyBracket)?;
        Ok(self.add("ObjectShapeNode", vec![lf(items)]))
    }

    // ConstExprParser

    fn text_node(&mut self, kind: &'static str, text: String, start: usize) -> NodeId {
        let n = self.add(kind, Vec::new());
        self.tree.node_mut(n).text = text;
        self.enrich(n, start)
    }

    fn parse_const_expr(&mut self, doctrine: bool) -> R<NodeId> {
        use TokType as T;
        let start = self.it.i;
        if self.it.is(T::Float) || self.it.is(T::Integer) {
            let kind = if self.it.is(T::Float) {
                "ConstExprFloatNode"
            } else {
                "ConstExprIntegerNode"
            };
            let text = self.it.cur().v.replace('_', "");
            self.it.next();
            return Ok(self.text_node(kind, text, start));
        }
        if doctrine && self.it.is(T::DoctrineAnnotationString) {
            self.it.next();
            let n = self.add("DoctrineConstExprStringNode", Vec::new());
            return Ok(self.enrich(n, start));
        }
        if self
            .it
            .is_any(&[T::SingleQuotedString, T::DoubleQuotedString])
        {
            if doctrine {
                if self.it.is(T::SingleQuotedString) {
                    return Err(ParseError);
                }
                self.it.next();
                self.parse_doctrine_string();
                let n = self.add("DoctrineConstExprStringNode", Vec::new());
                return Ok(self.enrich(n, start));
            }
            let text = string_text(self.it.cur());
            self.it.next();
            return Ok(self.text_node("ConstExprStringNode", text, start));
        }
        if self.it.is(T::Identifier) {
            let identifier = self.it.cur().v.clone();
            self.it.next();
            let lower = identifier.to_ascii_lowercase();
            match lower.as_str() {
                "true" | "false" | "null" => {
                    return Ok(self.text_node("ConstExprScalarNode", lower, start));
                }
                "array" => {
                    self.it.consume(T::OpenParentheses)?;
                    return self.parse_const_array(T::CloseParentheses, start, doctrine);
                }
                _ => {}
            }
            let n = self.add("ConstFetchNode", Vec::new());
            if self.it.try_consume(T::DoubleColon) {
                let mut name = String::new();
                let mut last = T::End;
                loop {
                    if last != T::Identifier && self.it.cur().t == T::Identifier {
                        name.push_str(&self.it.cur().v.clone());
                        self.it.consume(T::Identifier)?;
                        last = T::Identifier;
                        continue;
                    }
                    if last != T::Wildcard && self.it.try_consume(T::Wildcard) {
                        name.push('*');
                        last = T::Wildcard;
                        if !self.it.skipped_ws().is_empty() {
                            break;
                        }
                        continue;
                    }
                    if last == T::End {
                        self.it.consume(T::Wildcard)?;
                    }
                    break;
                }
                let node = self.tree.node_mut(n);
                node.class_name = identifier;
                node.name = name;
            } else {
                self.tree.node_mut(n).name = identifier;
            }
            return Ok(self.enrich(n, start));
        }
        if self.it.try_consume(T::OpenSquareBracket) {
            return self.parse_const_array(T::CloseSquareBracket, start, doctrine);
        }
        Err(ParseError)
    }

    fn parse_const_array(&mut self, end_token: TokType, start: usize, doctrine: bool) -> R<NodeId> {
        let mut items = Vec::new();
        if !self.it.try_consume(end_token) {
            loop {
                let item_start = self.it.i;
                let expr = self.parse_const_expr(doctrine)?;
                let item = if self.it.try_consume(TokType::DoubleArrow) {
                    let v = self.parse_const_expr(doctrine)?;
                    self.add("ConstExprArrayItemNode", vec![nf(expr), nf(v)])
                } else {
                    self.add("ConstExprArrayItemNode", vec![of(None), nf(expr)])
                };
                items.push(self.enrich(item, item_start));
                if !self.it.try_consume(TokType::Comma) || self.it.is(end_token) {
                    break;
                }
            }
            self.it.consume(end_token)?;
        }
        let n = self.add("ConstExprArrayNode", vec![lf(items)]);
        Ok(self.enrich(n, start))
    }
}

fn trim_ws(s: &str) -> String {
    s.trim_matches(|c| c == ' ' || c == '\t').to_string()
}

fn is_shape_kind(name: &str) -> bool {
    matches!(
        name,
        "array" | "list" | "non-empty-array" | "non-empty-list" | "object"
    )
}

/// The [1] groups of /([^/>]+)> over s, left to right.
fn end_tag_names(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'/' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'/' && b[j] != b'>' {
                j += 1;
            }
            if j > i + 1 && j < b.len() && b[j] == b'>' {
                out.push(&s[i + 1..j]);
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// pdWalk: visits id and its sub-nodes depth first, like NodeTraverser.
pub fn walk(tree: &Tree, id: NodeId, visit: &mut impl FnMut(NodeId)) {
    visit(id);
    for f in &tree.node(id).fields {
        match f {
            Field::List(l) => {
                for &c in l {
                    walk(tree, c, visit);
                }
            }
            Field::Node(Some(c)) => walk(tree, *c, visit),
            Field::Node(None) => {}
        }
    }
}

/// AnnotationHelper::getAnnotationNodesByType; looking for identifiers, it
/// skips the keys of array and object shapes and of Doctrine arguments.
pub fn nodes_by_type(tree: &Tree, id: NodeId, kind: &str) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut ignored = std::collections::HashSet::new();
    walk(tree, id, &mut |c| {
        let n = tree.node(c);
        if kind == "IdentifierTypeNode"
            && matches!(
                n.kind,
                "ArrayShapeItemNode" | "ObjectShapeItemNode" | "DoctrineArgument"
            )
            && let Some(k) = tree.child(c, 0)
        {
            ignored.insert(k);
        }
        if n.kind == kind && !ignored.contains(&c) {
            out.push(c);
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(doc: &str) -> (Tree, NodeId, Vec<Token>) {
        let (root, toks, _) = parse_with_newline(doc);
        let (tree, root) = root.expect("parses");
        (tree, root, toks)
    }

    fn span(tree: &Tree, id: NodeId) -> (&'static str, Option<usize>, Option<usize>) {
        let n = tree.node(id);
        (n.kind, n.start, n.end)
    }

    fn first_tag(tree: &Tree, root: NodeId) -> NodeId {
        tree.list(root, 0)[0]
    }

    #[test]
    fn lexes_numbers() {
        assert_eq!(match_float(b"1.5e3x"), 5);
        assert_eq!(match_float(b"1e5"), 3);
        assert_eq!(match_float(b".5"), 2);
        assert_eq!(match_float(b"1."), 2);
        assert_eq!(match_float(b"12"), 0);
        assert_eq!(match_float(b"1.e+"), 2);
        assert_eq!(match_int(b"0x1F_a"), 6);
        assert_eq!(match_int(b"0b2"), 1);
        assert_eq!(match_int(b"-1_000"), 6);
        assert_eq!(match_int(b"x"), 0);
    }

    #[test]
    fn parses_param_union() {
        // 0 "/** ", 1 @param, 2 ws, 3 int, 4 |, 5 string, 6 ws, 7 $a, 8 ws, 9 desc, 10 ws, 11 */, 12 end
        let (tree, root, toks) = parse("/** @param int|string $a desc */");
        assert_eq!(toks.len(), 13);
        assert_eq!(span(&tree, root), ("PhpDocNode", Some(0), Some(11)));
        let tag = first_tag(&tree, root);
        assert_eq!(span(&tree, tag), ("PhpDocTagNode", Some(1), Some(9)));
        assert_eq!(tree.node(tag).name, "@param");
        let value = tree.value(tag);
        assert_eq!(span(&tree, value), ("ParamTagValueNode", Some(3), Some(9)));
        assert_eq!(tree.node(value).text, "$a");
        let union = tree.child(value, 0).unwrap();
        assert_eq!(span(&tree, union), ("UnionTypeNode", Some(3), Some(5)));
        let names: Vec<_> = nodes_by_type(&tree, root, "IdentifierTypeNode")
            .into_iter()
            .map(|i| {
                (
                    tree.node(i).name.clone(),
                    tree.node(i).start,
                    tree.node(i).end,
                )
            })
            .collect();
        assert_eq!(
            names,
            [
                ("int".into(), Some(3), Some(3)),
                ("string".into(), Some(5), Some(5))
            ]
        );
    }

    #[test]
    fn parses_generic_return() {
        // 0 open, 1 @return, 2 ws, 3 array, 4 <, 5 string, 6 ",", 7 ws, 8 Foo, 9 >, 10 ws, 11 */
        let (tree, root, _) = parse("/** @return array<string, Foo> */");
        let value = tree.value(first_tag(&tree, root));
        assert_eq!(span(&tree, value), ("ReturnTagValueNode", Some(3), Some(9)));
        let generic = tree.child(value, 0).unwrap();
        assert_eq!(span(&tree, generic), ("GenericTypeNode", Some(3), Some(9)));
        assert_eq!(tree.node(generic).variances, ["invariant", "invariant"]);
        assert_eq!(tree.list(generic, 1).len(), 2);
    }

    #[test]
    fn parses_array_shape_var() {
        // 0 open, 1 @var, 2 ws, 3 array, 4 {, 5 a, 6 :, 7 ws, 8 int, 9 ",", 10 ws, 11 b, 12 ?, 13 :,
        // 14 ws, 15 string, 16 }, 17 ws, 18 $x, 19 ws, 20 */
        let (tree, root, _) = parse("/** @var array{a: int, b?: string} $x */");
        let value = tree.value(first_tag(&tree, root));
        assert_eq!(span(&tree, value), ("VarTagValueNode", Some(3), Some(18)));
        let shape = tree.child(value, 0).unwrap();
        assert_eq!(span(&tree, shape), ("ArrayShapeNode", Some(3), Some(16)));
        assert_eq!(tree.node(shape).text, "array");
        let items = tree.list(shape, 0);
        assert_eq!(
            span(&tree, items[0]),
            ("ArrayShapeItemNode", Some(5), Some(8))
        );
        assert_eq!(
            span(&tree, items[1]),
            ("ArrayShapeItemNode", Some(11), Some(15))
        );
        assert!(tree.node(items[1]).has(OPTIONAL));
        let idents: Vec<_> = nodes_by_type(&tree, root, "IdentifierTypeNode")
            .into_iter()
            .map(|i| tree.node(i).name.clone())
            .collect();
        assert_eq!(idents, ["int", "string"]);
    }

    #[test]
    fn parses_doctrine_tag() {
        // 0 open, 1 @ORM\Column, 2 (, 3 type, 4 =, 5 "string", 6 ",", 7 ws, 8 length, 9 =, 10 10,
        // 11 ), 12 ws, 13 */
        let (tree, root, toks) = parse("/** @ORM\\Column(type=\"string\", length=10) */");
        assert_eq!(toks[1].t, TokType::PhpdocTag);
        let tag = first_tag(&tree, root);
        assert_eq!(span(&tree, tag), ("PhpDocTagNode", Some(1), Some(11)));
        let value = tree.value(tag);
        assert_eq!(
            span(&tree, value),
            ("DoctrineTagValueNode", Some(2), Some(11))
        );
        let annotation = tree.child(value, 0).unwrap();
        assert_eq!(
            span(&tree, annotation),
            ("DoctrineAnnotation", Some(2), Some(11))
        );
        assert_eq!(tree.node(annotation).name, "@ORM\\Column");
        let args = tree.list(annotation, 0);
        assert_eq!(span(&tree, args[0]), ("DoctrineArgument", Some(3), Some(5)));
        assert_eq!(
            span(&tree, args[1]),
            ("DoctrineArgument", Some(8), Some(10))
        );
        assert_eq!(
            span(&tree, tree.child(args[0], 1).unwrap()).0,
            "DoctrineConstExprStringNode"
        );
        assert!(nodes_by_type(&tree, root, "IdentifierTypeNode").is_empty());
    }

    #[test]
    fn invalid_tag_value() {
        // 0 open, 1 @param, 2 ws, 3 int, 4 ws, 5 */
        let (tree, root, _) = parse("/** @param int */");
        let value = tree.value(first_tag(&tree, root));
        assert_eq!(
            span(&tree, value),
            ("InvalidTagValueNode", Some(3), Some(3))
        );
    }

    #[test]
    fn unclosed_doc_and_newline() {
        let (root, _, nl) = parse_with_newline("/**\r\n * @return int\r\n * text");
        let (tree, root) = root.unwrap();
        // the last child is the text node, so the invalid tag gets no name
        assert_eq!(tree.list(root, 0).len(), 1);
        let tag = first_tag(&tree, root);
        assert_eq!(tree.node(tag).name, "");
        assert_eq!(tree.node(tree.value(tag)).kind, "InvalidTagValueNode");
        assert_eq!(nl, "\r\n");
        assert!(parse_with_newline("no doc").0.is_none());
    }
}
