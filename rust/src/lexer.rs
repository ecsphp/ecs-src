//! Lossless PHP tokenizer producing a flat token list shaped like
//! token_get_all. Port of blink's `internal/lexer`.

use crate::token::{Kind, Part, Text, Token};

/// Converts source into tokens. Concatenating every value reproduces `src`.
pub fn lex(src: &[u8]) -> Vec<Token> {
    let mut l = Lexer {
        src,
        shared: std::rc::Rc::from(src),
        pos: 0,
        in_php: false,
        toks: Vec::with_capacity(src.len() / 3 + 8),
        halt: 0,
    };
    l.run();
    mark_attribute_closes(&mut l.toks);
    l.toks
}

/// Retags the "]" closing each "#[" as AttributeEnd, so bracket-depth scans
/// skip it, like php-cs-fixer's T_ATTRIBUTE_CLOSE.
fn mark_attribute_closes(toks: &mut [Token]) {
    for i in 0..toks.len() {
        if toks[i].kind != Kind::AttributeStart {
            continue;
        }
        let mut depth = 1;
        for t in toks.iter_mut().skip(i + 1) {
            if t.kind != Kind::Punct {
                continue;
            }
            match t.value.as_slice() {
                b"[" => depth += 1,
                b"]" => {
                    depth -= 1;
                    if depth == 0 {
                        t.kind = Kind::AttributeEnd;
                        break;
                    }
                }
                _ => {}
            }
        }
    }
}

/// A number token is an integer (T_LNUMBER), not a float (T_DNUMBER): no "." or
/// exponent, and it fits a 64-bit int.
pub fn is_integer_literal(v: &[u8]) -> bool {
    let (base, digits) = split_base(v);
    let is_float = base == 10 && digits.contains(['.', 'e']);
    !is_float
        && i64::from_str_radix(&digits, base).map_or_else(
            |e| *e.kind() != std::num::IntErrorKind::PosOverflow,
            |_| true,
        )
}

/// The value of an integer literal, in any base.
pub fn parse_integer(v: &[u8]) -> Option<i64> {
    let (base, digits) = split_base(v);
    i64::from_str_radix(&digits, base).ok()
}

fn split_base(v: &[u8]) -> (u32, String) {
    let lower: String = v
        .iter()
        .filter(|&&c| c != b'_')
        .map(|c| c.to_ascii_lowercase() as char)
        .collect();
    let is_float = || lower.contains(['.', 'e']);
    match lower.get(..2) {
        Some("0x") => (16, lower[2..].into()),
        Some("0b") => (2, lower[2..].into()),
        Some("0o") => (8, lower[2..].into()),
        Some(two) if two.starts_with('0') && !is_float() => (8, lower),
        _ => (10, lower),
    }
}

struct Lexer<'a> {
    src: &'a [u8],
    /// src, shared by the values of the tokens.
    shared: std::rc::Rc<[u8]>,
    pos: usize,
    in_php: bool,
    toks: Vec<Token>,
    /// Tokens still to lex after __halt_compiler: "(", ")", ";".
    halt: u8,
}

const OPERATORS: &[&[u8]] = &[
    b"<=>", b"===", b"!==", b"**=", b"...", b"<<=", b">>=", b"??=", b"?->", b"->", b"=>", b"==",
    b"!=", b"<>", b"<=", b">=", b"&&", b"||", b"++", b"--", b"+=", b"-=", b"*=", b"/=", b".=",
    b"%=", b"&=", b"|=", b"^=", b"::", b"??", b"**", b"<<", b">>", b"|>",
];

const MEMBER_MODIFIERS: &[&[u8]] = &[
    b"public",
    b"protected",
    b"private",
    b"static",
    b"abstract",
    b"final",
    b"readonly",
];

/// Reserved words (lowercase). Type names and true/false/null stay Ident.
fn is_keyword(lower: &[u8]) -> bool {
    matches!(
        lower,
        b"abstract"
            | b"and"
            | b"array"
            | b"as"
            | b"break"
            | b"callable"
            | b"case"
            | b"catch"
            | b"class"
            | b"clone"
            | b"const"
            | b"continue"
            | b"declare"
            | b"default"
            | b"do"
            | b"echo"
            | b"else"
            | b"elseif"
            | b"empty"
            | b"enddeclare"
            | b"endfor"
            | b"endforeach"
            | b"endif"
            | b"endswitch"
            | b"endwhile"
            | b"enum"
            | b"extends"
            | b"final"
            | b"finally"
            | b"fn"
            | b"for"
            | b"foreach"
            | b"function"
            | b"global"
            | b"goto"
            | b"if"
            | b"implements"
            | b"include"
            | b"include_once"
            | b"instanceof"
            | b"insteadof"
            | b"interface"
            | b"isset"
            | b"list"
            | b"match"
            | b"namespace"
            | b"new"
            | b"or"
            | b"print"
            | b"private"
            | b"protected"
            | b"public"
            | b"readonly"
            | b"require"
            | b"require_once"
            | b"return"
            | b"static"
            | b"switch"
            | b"throw"
            | b"trait"
            | b"try"
            | b"unset"
            | b"use"
            | b"var"
            | b"while"
            | b"xor"
            | b"yield"
    )
}

/// A word of up to 16 bytes in lowercase, on the stack.
#[derive(Default)]
struct Lower {
    buf: [u8; 16],
    len: usize,
}

impl Lower {
    fn of(word: &[u8]) -> Option<Self> {
        let mut lower = Lower {
            buf: [0; 16],
            len: word.len(),
        };
        lower.buf.get_mut(..word.len())?.copy_from_slice(word);
        lower.buf[..word.len()].make_ascii_lowercase();
        Some(lower)
    }

    fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_ident_start(c: u8) -> bool {
    c == b'_' || c.is_ascii_alphabetic() || c >= 0x80
}

fn is_ident(c: u8) -> bool {
    is_ident_start(c) || is_digit(c)
}

fn is_trivia(k: Kind) -> bool {
    matches!(k, Kind::Whitespace | Kind::Comment | Kind::DocComment)
}

fn starts_with_ci(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay[..needle.len()].eq_ignore_ascii_case(needle)
}

type DigitFn = fn(u8) -> bool;

impl<'a> Lexer<'a> {
    fn emit(&mut self, kind: Kind, start: usize) {
        self.push(kind, Part::Whole, start, self.pos);
    }

    fn push(&mut self, kind: Kind, part: Part, start: usize, end: usize) {
        self.toks.push(Token {
            kind,
            part,
            value: Text::shared(&self.shared, start, end),
            pos: start,
        });
    }

    fn byte_at(&self, p: usize) -> u8 {
        self.src.get(p).copied().unwrap_or(0)
    }

    fn has_prefix(&self, s: &[u8]) -> bool {
        self.src[self.pos..].starts_with(s)
    }

    fn run(&mut self) {
        while self.pos < self.src.len() {
            let n = self.toks.len();
            if self.in_php {
                self.lex_php();
            } else {
                self.lex_html();
            }
            if self.halted_after(n) {
                // token_get_all returns the data after "__halt_compiler();"
                // as one T_INLINE_HTML
                if self.pos < self.src.len() {
                    self.push(Kind::InlineHtml, Part::Whole, self.pos, self.src.len());
                    self.pos = self.src.len();
                }
                return;
            }
        }
    }

    fn halted_after(&mut self, n: usize) -> bool {
        for i in n..self.toks.len() {
            let tk = &self.toks[i];
            if self.halt > 0 {
                if !is_trivia(tk.kind) {
                    self.halt -= 1;
                    if self.halt == 0 {
                        return true;
                    }
                }
            } else if tk.kind == Kind::Ident && tk.value.eq_ignore_ascii_case(b"__halt_compiler") {
                let p = self.significant_before_index(i);
                if p != b"->" && p != b"?->" {
                    self.halt = 3;
                }
            }
        }
        false
    }

    fn significant_before_index(&self, i: usize) -> &[u8] {
        self.toks[..i]
            .iter()
            .rev()
            .find(|t| !is_trivia(t.kind))
            .map_or(&[][..], |t| t.value.as_slice())
    }

    fn lex_html(&mut self) {
        let start = self.pos;
        loop {
            match find(&self.src[self.pos..], b"<?") {
                None => {
                    self.pos = self.src.len();
                    break;
                }
                Some(idx) => {
                    self.pos += idx;
                    if self.is_open_tag_here() {
                        break;
                    }
                    // "<?xml" stays inline HTML
                    self.pos += 2;
                }
            }
        }
        if self.pos > start {
            self.push(Kind::InlineHtml, Part::Whole, start, self.pos);
        }
        if self.pos < self.src.len() {
            self.lex_open_tag();
            self.in_php = true;
        }
    }

    fn is_open_tag_here(&self) -> bool {
        if self.at_full_open_tag() || self.has_prefix(b"<?=") {
            return true;
        }
        !starts_with_ci(&self.src[self.pos + 2..], b"xml")
    }

    /// "<?php" in any case, followed by whitespace or the end of the file.
    fn at_full_open_tag(&self) -> bool {
        let rest = &self.src[self.pos..];
        if !starts_with_ci(rest, b"<?php") {
            return false;
        }
        rest.len() == 5 || is_space(rest[5])
    }

    fn lex_open_tag(&mut self) {
        let start = self.pos;
        if self.at_full_open_tag() {
            self.pos += 5;
        } else if self.has_prefix(b"<?=") {
            self.pos += 3;
        } else {
            self.pos += 2;
        }
        self.emit(Kind::OpenTag, start);
    }

    fn lex_php(&mut self) {
        let start = self.pos;
        let c = self.src[self.pos];

        if self.has_prefix(b"?>") {
            self.pos += 2;
            self.emit(Kind::CloseTag, start);
            self.in_php = false;
        } else if self.has_prefix(b"<<<") {
            if !self.lex_heredoc(start) {
                self.pos += self.match_operator().max(1);
                self.emit(Kind::Punct, start);
            }
        } else if is_space(c) {
            while self.pos < self.src.len() && is_space(self.src[self.pos]) {
                self.pos += 1;
            }
            self.emit(Kind::Whitespace, start);
        } else if c == b'$' {
            self.pos = self.label_end(self.pos + 1);
            self.emit(Kind::Variable, start);
        } else if self.has_prefix(b"#[") {
            self.pos += 2;
            self.emit(Kind::AttributeStart, start);
        } else if self.has_prefix(b"//") || c == b'#' {
            self.lex_line_comment(start);
        } else if self.has_prefix(b"/*") {
            self.lex_block_comment(start);
        } else if matches!(c, b'b' | b'B') && self.lex_binary_string(start) {
        } else if c == b'\'' || c == b'"' || c == b'`' {
            self.lex_string(start, c);
        } else if is_digit(c) || (c == b'.' && is_digit(self.byte_at(self.pos + 1))) {
            self.pos = self.scan_number(self.pos);
            self.emit(Kind::Number, start);
        } else if is_ident_start(c) {
            self.pos = self.label_end(self.pos);
            let word = &self.src[start..self.pos];
            let kind = self.ident_kind(word);
            if kind == Kind::Keyword && self.at_set_modifier_suffix(word) {
                self.pos += 5;
            }
            if kind == Kind::Keyword && word.eq_ignore_ascii_case(b"yield") {
                self.pos = self.yield_from_end(self.pos);
            }
            self.emit(kind, start);
        } else {
            self.pos += self.match_operator().max(1);
            self.emit(Kind::Punct, start);
        }
    }

    /// Classifies an identifier run as Keyword or Ident. A reserved word where
    /// PHP only accepts a name is T_STRING, as token_get_all(TOKEN_PARSE) says.
    fn ident_kind(&self, word: &[u8]) -> Kind {
        // no keyword is longer than 16 bytes, so a longer word is a name
        let Some(lw) = Lower::of(word) else {
            return Kind::Ident;
        };
        let lw = lw.as_slice();
        if !is_keyword(lw) {
            return Kind::Ident;
        }
        let prev = self.significant_before(0);
        if prev == b"->" || prev == b"?->" || prev == b"::" || prev == b"\\" {
            return Kind::Ident;
        }
        let lp = Lower::of(prev).unwrap_or_default();
        let lp = lp.as_slice();
        // a function or method name, also "function &list()"
        if self.keyword_before(0, b"function")
            || (lp == b"&" && self.keyword_before(1, b"function"))
        {
            return Kind::Ident;
        }
        // a namespace segment like "Enum\Action"
        if self.byte_at(self.pos) == b'\\' {
            return Kind::Ident;
        }
        let next = self.skip_trivia(self.pos);
        // a constant or enum case name: no reserved word is followed by a single "="
        if self.byte_at(next) == b'=' {
            let c = self.byte_at(next + 1);
            if c != b'=' && c != b'>' {
                // TOKEN_PARSE retags the last token spelled like the constant
                // name, so "const PUBLIC = A::PUBLIC" keeps T_PUBLIC
                if lp != b"case" && self.word_in_value(next + 1, word) {
                    return Kind::Keyword;
                }
                return Kind::Ident;
            }
        }
        // a constant name after "const", unless it is the type of "const array LIST"
        let nb = self.byte_at(next);
        if lp == b"const" && !is_ident_start(nb) && nb != b'|' && nb != b'&' {
            return Kind::Ident;
        }
        // a named argument "f(else: 1)"
        if (prev == b"(" || prev == b",") && nb == b':' && self.byte_at(next + 1) != b':' {
            return Kind::Ident;
        }
        // an enum case "case Default;"
        if lp == b"case" && nb == b';' {
            return Kind::Ident;
        }
        // a trait method alias "foo as list;" or "foo as protected list;"
        if nb == b';' {
            if lp == b"as" && !MEMBER_MODIFIERS.contains(&lw) {
                return Kind::Ident;
            }
            if MEMBER_MODIFIERS.contains(&lp)
                && self.significant_before(1).eq_ignore_ascii_case(b"as")
            {
                return Kind::Ident;
            }
        }
        // the method of a trait alias "{ list as protected; }", not "{ case As; }"
        if (prev == b"{" || prev == b";")
            && self.word_at(next, b"as")
            && is_ident_start(self.byte_at(self.skip_trivia(next + 2)))
        {
            return Kind::Ident;
        }
        // a call to a function named readonly, unless "(" opens a DNF type
        if lw == b"readonly" && nb == b'(' && !self.dnf_type_at(next) {
            return Kind::Ident;
        }
        // "enum" is the keyword only before a name
        if lw == b"enum" && !self.enum_keyword_at(next) {
            return Kind::Ident;
        }
        Kind::Keyword
    }

    fn significant_token_before(&self, mut n: usize) -> Option<&Token> {
        for tk in self.toks.iter().rev() {
            if is_trivia(tk.kind) {
                continue;
            }
            if n == 0 {
                return Some(tk);
            }
            n -= 1;
        }
        None
    }

    fn significant_before(&self, n: usize) -> &[u8] {
        self.significant_token_before(n)
            .map_or(&[][..], |t| t.value.as_slice())
    }

    fn keyword_before(&self, n: usize, word: &[u8]) -> bool {
        self.significant_token_before(n)
            .is_some_and(|t| t.kind == Kind::Keyword && t.value.eq_ignore_ascii_case(word))
    }

    /// The source at p spells word, in any case, as a whole name.
    fn word_at(&self, p: usize, word: &[u8]) -> bool {
        p + word.len() <= self.src.len()
            && self.src[p..p + word.len()].eq_ignore_ascii_case(word)
            && !is_ident(self.byte_at(p + word.len()))
    }

    /// word (exact case) appears as a whole name in the constant value starting
    /// at p, which ends at the first "," or ";" outside brackets.
    fn word_in_value(&self, mut p: usize, word: &[u8]) -> bool {
        let src = self.src;
        let mut depth = 0usize;
        while p < src.len() {
            let c = src[p];
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                b',' | b';' if depth == 0 => return false,
                b'\'' | b'"' => {
                    p += 1;
                    while p < src.len() && src[p] != c {
                        if src[p] == b'\\' {
                            p += 1;
                        }
                        p += 1;
                    }
                }
                b'#' | b'/' if c == b'#' || matches!(self.byte_at(p + 1), b'*' | b'/') => {
                    // "#[" is no comment, so skip_trivia stays put; step over it
                    p = self.skip_trivia(p).max(p + 1);
                    continue;
                }
                _ if is_ident_start(c) => {
                    let start = p;
                    p = self.label_end(p);
                    if &src[start..p] == word {
                        return true;
                    }
                    continue;
                }
                _ => {}
            }
            p += 1;
        }
        false
    }

    /// The "(" at p opens the conjunction of a DNF type "(A&B)|C".
    fn dnf_type_at(&self, mut p: usize) -> bool {
        p += 1;
        while p < self.src.len() && self.src[p] != b')' {
            let c = self.src[p];
            if !is_ident(c) && !is_space(c) && c != b'\\' && c != b'&' {
                return false;
            }
            p += 1;
        }
        self.byte_at(self.skip_trivia(p + 1)) == b'|'
    }

    /// "enum" ending at self.pos is T_ENUM: trivia, then a name other than
    /// extends or implements.
    fn enum_keyword_at(&self, next: usize) -> bool {
        if next == self.pos || next >= self.src.len() || !is_ident_start(self.src[next]) {
            return false;
        }
        let rest = &self.src[next..];
        !(starts_with_ci(rest, b"extends") || starts_with_ci(rest, b"implements"))
    }

    /// Offset of the first byte at or after p that is not whitespace or comment.
    fn skip_trivia(&self, mut p: usize) -> usize {
        let src = self.src;
        while p < src.len() {
            let rest = &src[p..];
            if is_space(src[p]) {
                p += 1;
            } else if rest.starts_with(b"/*") {
                match find(&rest[2..], b"*/") {
                    None => return src.len(),
                    Some(end) => p += 2 + end + 2,
                }
            } else if rest.starts_with(b"//") || (src[p] == b'#' && !rest.starts_with(b"#[")) {
                while p < src.len()
                    && src[p] != b'\n'
                    && src[p] != b'\r'
                    && !src[p..].starts_with(b"?>")
                {
                    p += 1;
                }
            } else {
                return p;
            }
        }
        p
    }

    /// PHP's scanner makes one T_YIELD_FROM token of "yield from", comments included.
    fn yield_from_end(&self, p: usize) -> usize {
        let next = self.skip_trivia(p);
        if next == p || !self.word_at(next, b"from") {
            return p;
        }
        next + 4
    }

    /// PHP 8.4 lexes "private(set)" as one token (T_PRIVATE_SET).
    fn at_set_modifier_suffix(&self, word: &[u8]) -> bool {
        [&b"public"[..], b"protected", b"private"]
            .iter()
            .any(|m| word.eq_ignore_ascii_case(m))
            && starts_with_ci(&self.src[self.pos..], b"(set)")
    }

    fn match_operator(&self) -> usize {
        let rest = &self.src[self.pos..];
        // most punctuation, like "(" or ";", starts no operator
        if !matches!(
            rest.first(),
            Some(
                b'<' | b'='
                    | b'!'
                    | b'*'
                    | b'.'
                    | b'>'
                    | b'?'
                    | b'-'
                    | b'&'
                    | b'|'
                    | b'+'
                    | b'/'
                    | b'%'
                    | b'^'
                    | b':'
            )
        ) {
            return 0;
        }
        OPERATORS
            .iter()
            .find(|op| rest.starts_with(op))
            .map_or(0, |op| op.len())
    }

    fn lex_line_comment(&mut self, start: usize) {
        while self.pos < self.src.len() && !matches!(self.src[self.pos], b'\n' | b'\r') {
            // a ?> ends a line comment in PHP
            if self.has_prefix(b"?>") {
                break;
            }
            self.pos += 1;
        }
        self.emit(Kind::Comment, start);
    }

    fn lex_block_comment(&mut self, start: usize) {
        self.pos += 2;
        while self.pos < self.src.len() && !self.has_prefix(b"*/") {
            self.pos += 1;
        }
        if self.has_prefix(b"*/") {
            self.pos += 2;
        }
        let val = &self.src[start..self.pos];
        // "/**" followed by whitespace is a doc comment; "/**/" and "/***/" are not
        let kind = if val.starts_with(b"/**") && val.len() > 3 && is_space(val[3]) {
            Kind::DocComment
        } else {
            Kind::Comment
        };
        self.emit(kind, start);
    }

    fn lex_string(&mut self, start: usize, quote: u8) {
        if quote == b'"' || quote == b'`' {
            let src = self.src;
            let close_at = move |p: usize| (src[p] == quote).then_some(p + 1);
            self.lex_encapsed(start, self.pos + 1, &close_at);
            return;
        }
        self.pos += 1;
        while self.pos < self.src.len() {
            let c = self.src[self.pos];
            if c == b'\\' && self.pos + 1 < self.src.len() {
                self.pos += 2;
                continue;
            }
            self.pos += 1;
            if c == quote {
                break;
            }
        }
        self.emit(Kind::String, start);
    }

    /// A string with the binary prefix "b" is one token, as PHP's scanner reads it.
    fn lex_binary_string(&mut self, start: usize) -> bool {
        let q = self.byte_at(start + 1);
        if q == b'\'' || q == b'"' {
            self.pos = start + 1;
            self.lex_string(start, q);
            return true;
        }
        if self.src[start + 1..].starts_with(b"<<<") {
            self.pos = start + 1;
            if self.lex_heredoc(start) {
                return true;
            }
            self.pos = start;
        }
        false
    }

    /// Lexes the body of an interpolating literal from `body` on, as PHP's
    /// scanner does: "$name" with one "[offset]" or "->name", and the
    /// expression of "{$" or "${", lex as code; each run of text between is
    /// one String token. `close_at` returns the end of the closing delimiter
    /// starting at p.
    fn lex_encapsed(
        &mut self,
        start: usize,
        body: usize,
        close_at: &dyn Fn(usize) -> Option<usize>,
    ) {
        self.pos = body;
        let mut chunk_start = start;
        let mut chunks: Vec<usize> = Vec::new();
        let src = self.src;
        while self.pos < src.len() {
            if let Some(end) = close_at(self.pos) {
                self.pos = end;
                break;
            }
            let c = src[self.pos];
            let next = self.byte_at(self.pos + 1);
            if c == b'\\' && self.pos + 1 < src.len() {
                self.pos += 2;
                continue;
            }
            if c == b'$' && self.pos + 1 < src.len() && is_ident_start(next) {
                self.emit_chunk(chunk_start, &mut chunks);
                self.lex_simple_interpolation();
                chunk_start = self.pos;
                continue;
            }
            if c == b'$' && next == b'{' {
                self.pos += 2;
                // ST_LOOKING_FOR_VARNAME: "${name}" / "${name[" names a variable
                let p = self.label_end(self.pos);
                if p > self.pos && p < src.len() && (src[p] == b'[' || src[p] == b'}') {
                    self.pos = p;
                }
                if self.byte_at(self.pos) == b'}' {
                    continue;
                }
                self.emit_chunk(chunk_start, &mut chunks);
                self.lex_interpolated_expr();
                chunk_start = self.pos;
                continue;
            }
            if c == b'{' && next == b'$' {
                // the "{" (T_CURLY_OPEN) stays in this chunk
                self.pos += 1;
                self.emit_chunk(chunk_start, &mut chunks);
                self.lex_interpolated_expr();
                chunk_start = self.pos;
                continue;
            }
            self.pos += 1;
        }
        self.emit_chunk(chunk_start, &mut chunks);
        match chunks.len() {
            0 => {}
            1 => self.toks[chunks[0]].part = Part::Whole,
            n => {
                self.toks[chunks[0]].part = Part::Head;
                self.toks[chunks[n - 1]].part = Part::Tail;
            }
        }
    }

    fn emit_chunk(&mut self, chunk_start: usize, chunks: &mut Vec<usize>) {
        if self.pos > chunk_start {
            self.push(Kind::String, Part::Mid, chunk_start, self.pos);
            chunks.push(self.toks.len() - 1);
        }
    }

    /// Lexes the expression of "{$...}" or "${...}" up to its closing "}".
    fn lex_interpolated_expr(&mut self) {
        let mut depth = 1;
        while self.pos < self.src.len() {
            if self.src[self.pos] == b'}' && depth == 1 {
                return;
            }
            let before = self.toks.len();
            self.lex_php();
            if self.toks.len() == before {
                return;
            }
            let tk = &self.toks[self.toks.len() - 1];
            if tk.kind == Kind::Punct {
                match tk.value.as_slice() {
                    b"{" => depth += 1,
                    b"}" => depth -= 1,
                    _ => {}
                }
            }
        }
    }

    /// "$name" in a literal, with the one "[offset]", "->name" or "?->name"
    /// PHP's scanner takes after it.
    fn lex_simple_interpolation(&mut self) {
        let start = self.pos;
        self.pos = self.label_end(self.pos + 1);
        self.emit(Kind::Variable, start);
        if self.byte_at(self.pos) == b'[' {
            self.lex_var_offset();
        } else if self.has_prefix(b"->") && is_ident_start(self.byte_at(self.pos + 2)) {
            self.emit_punct_then_label(2);
        } else if self.has_prefix(b"?->") && is_ident_start(self.byte_at(self.pos + 3)) {
            self.emit_punct_then_label(3);
        }
    }

    fn emit_punct_then_label(&mut self, n: usize) {
        let start = self.pos;
        self.pos += n;
        self.emit(Kind::Punct, start);
        let start = self.pos;
        self.pos = self.label_end(self.pos);
        self.emit(Kind::Ident, start);
    }

    /// The "[offset]" of a simple interpolation (ST_VAR_OFFSET).
    fn lex_var_offset(&mut self) {
        let start = self.pos;
        self.pos += 1;
        self.emit(Kind::Punct, start);
        while self.pos < self.src.len() {
            let start = self.pos;
            let c = self.src[self.pos];
            if c == b']' {
                self.pos += 1;
                self.emit(Kind::Punct, start);
                return;
            } else if is_digit(c) {
                self.pos = self.scan_num_string(self.pos);
                self.emit(Kind::Number, start);
            } else if c == b'$' && is_ident_start(self.byte_at(self.pos + 1)) {
                self.pos = self.label_end(self.pos + 1);
                self.emit(Kind::Variable, start);
            } else if is_ident_start(c) {
                self.pos = self.label_end(self.pos);
                self.emit(Kind::Ident, start);
            } else if b" \t\n\r\\'#\"`".contains(&c) {
                return;
            } else {
                self.pos += 1;
                self.emit(Kind::Punct, start);
            }
        }
    }

    fn scan_num_string(&self, p: usize) -> usize {
        match self.based_digit(p) {
            Some(digit) => self.scan_digits(p + 2, digit),
            None => self.scan_digits(p, is_digit),
        }
    }

    fn label_end(&self, mut p: usize) -> usize {
        while p < self.src.len() && is_ident(self.src[p]) {
            p += 1;
        }
        p
    }

    /// Lexes the heredoc or nowdoc whose "<<<" is at self.pos, or reports
    /// false when the "<<<" opens none.
    fn lex_heredoc(&mut self, start: usize) -> bool {
        let src = self.src;
        let mut p = self.pos + 3;
        while p < src.len() && (src[p] == b' ' || src[p] == b'\t') {
            p += 1;
        }
        let mut quote = 0u8;
        if p < src.len() && (src[p] == b'\'' || src[p] == b'"') {
            quote = src[p];
            p += 1;
        }
        let label_start = p;
        p = self.label_end(p);
        if p == label_start || is_digit(src[label_start]) {
            return false;
        }
        let label = &src[label_start..p];
        if quote != 0 {
            if p >= src.len() || src[p] != quote {
                return false;
            }
            p += 1;
        }
        // the opener must end the line
        if p < src.len() && src[p] == b'\r' {
            p += 1;
        }
        if p >= src.len() || src[p] != b'\n' {
            return false;
        }
        let body = p + 1;
        let close_at = move |p: usize| -> Option<usize> {
            if p != body && src[p - 1] != b'\n' {
                return None;
            }
            let mut q = p;
            while q < src.len() && (src[q] == b' ' || src[q] == b'\t') {
                q += 1;
            }
            if !src[q..].starts_with(label) {
                return None;
            }
            let after = q + label.len();
            (after >= src.len() || !is_ident(src[after])).then_some(after)
        };
        if quote == b'\'' {
            self.pos = (body..src.len()).find_map(close_at).unwrap_or(src.len());
            self.emit(Kind::String, start);
            return true;
        }
        self.lex_encapsed(start, body, &close_at);
        true
    }

    /// End of the number literal starting at p, following PHP's scanner.
    fn scan_number(&self, p: usize) -> usize {
        if let Some(digit) = self.based_digit(p) {
            return self.scan_digits(p + 2, digit);
        }
        let mut end = self.scan_digits(p, is_digit);
        if self.byte_at(end) == b'.' && (end > p || is_digit(self.byte_at(end + 1))) {
            end = self.scan_digits(end + 1, is_digit);
        }
        if matches!(self.byte_at(end), b'e' | b'E') {
            let mut e = end + 1;
            if matches!(self.byte_at(e), b'+' | b'-') {
                e += 1;
            }
            if is_digit(self.byte_at(e)) {
                end = self.scan_digits(e, is_digit);
            }
        }
        end
    }

    fn based_digit(&self, p: usize) -> Option<DigitFn> {
        let digit: DigitFn = match self.byte_at(p + 1) {
            b'x' | b'X' => |c: u8| c.is_ascii_hexdigit(),
            b'b' | b'B' => |c: u8| c == b'0' || c == b'1',
            b'o' | b'O' => |c: u8| (b'0'..=b'7').contains(&c),
            _ => return None,
        };
        (self.byte_at(p) == b'0' && digit(self.byte_at(p + 2))).then_some(digit)
    }

    /// End of the run of digits at p, where "_" may separate two digits.
    fn scan_digits(&self, mut p: usize, digit: DigitFn) -> usize {
        while p < self.src.len()
            && (digit(self.src[p])
                || (self.src[p] == b'_'
                    && p > 0
                    && digit(self.src[p - 1])
                    && digit(self.byte_at(p + 1))))
        {
            p += 1;
        }
        p
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
