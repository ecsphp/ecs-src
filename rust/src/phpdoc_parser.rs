//! The tags and types in a doc comment, as phpstan/phpdoc-parser finds them: a
//! port of its lexer and of the way its parsers walk over the tokens.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Reference,
    Union,
    Intersection,
    Nullable,
    OpenParen,
    CloseParen,
    OpenAngle,
    CloseAngle,
    OpenSquare,
    CloseSquare,
    Comma,
    Variadic,
    DoubleColon,
    DoubleArrow,
    Equal,
    OpenDoc,
    CloseDoc,
    Tag,
    DoctrineTag,
    Float,
    Integer,
    SingleQuoted,
    DoubleQuoted,
    DoctrineString,
    Identifier,
    This,
    Variable,
    Space,
    Eol,
    Other,
    End,
    Colon,
    Wildcard,
    OpenCurly,
    CloseCurly,
    Negated,
    Arrow,
    Comment,
}

struct Token {
    kind: Kind,
    range: Range<usize>,
}

/// A name used as a type. The node also has the parentheses around the name.
pub struct TypeName {
    pub name: Range<usize>,
    pub node: Range<usize>,
}

/// The names in the types of the valid tags of a doc comment, in order.
pub fn type_names(doc: &[u8]) -> Vec<TypeName> {
    let tokens = lex(doc);
    let Some(p) = parse(doc, &tokens) else {
        return Vec::new();
    };
    p.names
        .iter()
        .map(|n| TypeName {
            name: tokens[n.token].range.clone(),
            node: tokens[n.start].range.start..tokens[n.end].range.end,
        })
        .collect()
}

/// The names of the tags of a doc comment, with the "@".
pub fn tag_names(doc: &[u8]) -> Vec<Range<usize>> {
    let tokens = lex(doc);
    let tags = parse(doc, &tokens).map_or(Vec::new(), |p| p.tags);
    tags.iter()
        .map(|tag| tokens[tag.start].range.clone())
        .collect()
}

/// Where a comma is missing after the last item of an array shape over several lines.
pub fn missing_shape_commas(doc: &[u8]) -> Vec<usize> {
    let tokens = lex(doc);
    let shapes = parse(doc, &tokens).map_or(Vec::new(), |p| p.shapes);
    let last_item = |&(open, close): &(usize, usize)| {
        if !doc[tokens[open].range.start..tokens[close].range.start].contains(&b'\n') {
            return None;
        }
        let is_item =
            |&i: &usize| !matches!(tokens[i].kind, Kind::Space | Kind::Eol | Kind::Comment);
        let last = (open + 1..close).rev().find(is_item)?;
        (tokens[last].kind != Kind::Comma).then_some(tokens[last].range.end)
    };
    let mut commas: Vec<usize> = shapes.iter().filter_map(last_item).collect();
    commas.sort_unstable();
    commas
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind {
    Name,
    This,
    Generic,
    Callable,
    Shape,
    ObjectShape,
    Constant,
    /// "Foo[]"
    Array,
    /// "Foo['bar']"
    Offset,
    Union,
    Intersection,
    Nullable,
    Conditional,
}

pub struct DocType {
    pub kind: TypeKind,
    pub range: Range<usize>,
    /// How Printer::print writes it, but for parentheses that it does not need.
    pub text: Vec<u8>,
    /// The types of a union or intersection, or the one that an array has.
    pub members: Vec<DocType>,
}

/// A tag of a doc comment.
pub struct DocTag {
    /// The name with its "@".
    pub name: Range<usize>,
    /// The end of the last text of the tag.
    pub end: usize,
    /// The parser understands what follows the name.
    pub is_valid: bool,
    /// The type of a valid "@param", "@return", "@var" or "@throws".
    pub doc_type: Option<DocType>,
    pub variable: Option<Range<usize>>,
    pub has_description: bool,
    /// The first "Foo[]" in it, with the innermost union that this is a member of.
    pub array: Option<(DocType, Option<DocType>)>,
}

/// The tags of a doc comment, or None when the parser rejects it.
pub fn tags(doc: &[u8]) -> Option<Vec<DocTag>> {
    let tokens = lex(doc);
    let p = parse(doc, &tokens)?;
    Some(p.tags.iter().map(|tag| p.doc_tag(tag)).collect())
}

/// The unions in the types of the valid tags of a doc comment, outer ones first.
pub fn unions(doc: &[u8]) -> Vec<DocType> {
    let tokens = lex(doc);
    let Some(p) = parse(doc, &tokens) else {
        return Vec::new();
    };
    let unions = p.lists.iter().filter(|(t, _)| t.kind == TypeKind::Union);
    let mut unions: Vec<DocType> = unions.map(|&(t, _)| p.doc_type(t)).collect();
    unions.sort_by_key(|t| (t.range.start, usize::MAX - t.range.end));
    unions
}

fn parse<'a>(doc: &'a [u8], tokens: &'a [Token]) -> Option<Parser<'a>> {
    let mut p = Parser {
        doc,
        tokens,
        i: 0,
        skips_eol: false,
        names: Vec::new(),
        arrays: Vec::new(),
        lists: Vec::new(),
        tags: Vec::new(),
        typed: Typed::default(),
        shapes: Vec::new(),
    };
    p.skip_irrelevant();
    p.parse()?;
    Some(p)
}

fn is_name_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_closing(kind: Option<Kind>) -> bool {
    matches!(
        kind,
        Some(Kind::CloseParen | Kind::CloseAngle | Kind::CloseCurly)
    )
}

fn is_name_char(c: u8) -> bool {
    is_name_start(c) || c.is_ascii_digit()
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Lexing stops where no pattern matches.
fn lex(v: &[u8]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < v.len() {
        let (len, kind) = lex_one(&v[pos..]);
        if len == 0 {
            break;
        }
        out.push(Token {
            kind,
            range: pos..pos + len,
        });
        pos += len;
    }
    out.push(Token {
        kind: Kind::End,
        range: pos..pos,
    });
    out
}

fn count(v: &[u8], accepts: impl Fn(u8) -> bool) -> usize {
    v.iter().take_while(|&&c| accepts(c)).count()
}

fn lex_one(v: &[u8]) -> (usize, Kind) {
    let at = |i: usize| v.get(i).copied().unwrap_or(0);
    let blanks = count(v, |c| matches!(c, b' ' | b'\t'));
    if blanks > 0 {
        return (blanks, Kind::Space);
    }
    let len = identifier_len(v);
    if len > 0 {
        return (len, Kind::Identifier);
    }
    if is_this(v) {
        return (5, Kind::This);
    }
    if v[0] == b'$' && is_name_start(at(1)) {
        return (1 + count(&v[1..], is_name_char), Kind::Variable);
    }
    if v.starts_with(b"//")
        && let Some(len) = comment_len(v)
    {
        return (len, Kind::Comment);
    }
    for (text, kind) in [
        (&b"..."[..], Kind::Variadic),
        (b"::", Kind::DoubleColon),
        (b"=>", Kind::DoubleArrow),
        (b"->", Kind::Arrow),
        (b"*/", Kind::CloseDoc),
        (b"|", Kind::Union),
        (b"?", Kind::Nullable),
        (b"!", Kind::Negated),
        (b"(", Kind::OpenParen),
        (b")", Kind::CloseParen),
        (b"<", Kind::OpenAngle),
        (b">", Kind::CloseAngle),
        (b"[", Kind::OpenSquare),
        (b"]", Kind::CloseSquare),
        (b"{", Kind::OpenCurly),
        (b"}", Kind::CloseCurly),
        (b",", Kind::Comma),
        (b"=", Kind::Equal),
        (b":", Kind::Colon),
    ] {
        if v.starts_with(text) {
            return (text.len(), kind);
        }
    }
    match v[0] {
        b'&' if precedes_variable(&v[1..]) => return (1, Kind::Reference),
        b'&' => return (1, Kind::Intersection),
        b'/' if v.starts_with(b"/**") && is_space(at(3)) => {
            return (3 + usize::from(at(3) == b' '), Kind::OpenDoc);
        }
        b'@' => {
            if let Some(len) = tag_len(v) {
                return (len, Kind::Tag);
            }
            if let Some(len) = doctrine_tag_len(v) {
                return (len, Kind::DoctrineTag);
            }
        }
        b'\r' | b'\n' => {
            let mut e = usize::from(v[0] == b'\r');
            if at(e) == b'\n' {
                e += 1;
                e += count(&v[e..], |c| matches!(c, b' ' | b'\t'));
                if at(e) == b'*' && at(e + 1) != b'/' {
                    e += 1 + usize::from(at(e + 1) == b' ');
                }
                return (e, Kind::Eol);
            }
        }
        b'\'' | b'"' => {
            if let Some(len) = quoted_len(v) {
                let is_single = v[0] == b'\'';
                let kind = [Kind::DoubleQuoted, Kind::SingleQuoted][usize::from(is_single)];
                return (len, kind);
            }
            if v[0] == b'"'
                && let Some(len) = doctrine_string_len(v)
            {
                return (len, Kind::DoctrineString);
            }
        }
        _ => {}
    }
    if let Some(number) = number_len(v) {
        return number;
    }
    if v[0] == b'*' {
        return (1, Kind::Wildcard);
    }
    let mut e = 0;
    while e < v.len() && !is_space(v[e]) && !v[e..].starts_with(b"*/") {
        e += 1;
    }
    (e, Kind::Other)
}

fn is_this(v: &[u8]) -> bool {
    v.len() >= 5
        && v[0] == b'$'
        && v[1..5].eq_ignore_ascii_case(b"this")
        && !v.get(5).is_some_and(|&c| is_name_char(c))
}

/// Names can have "\" and "-" in them.
fn identifier_len(v: &[u8]) -> usize {
    let mut len = 0;
    loop {
        let start = len + usize::from(v.get(len) == Some(&b'\\'));
        if !v.get(start).is_some_and(|&c| is_name_start(c)) {
            return len;
        }
        len = start + count(&v[start..], |c| is_name_char(c) || c == b'-');
    }
}

/// The "&" before v is a reference, not an intersection.
fn precedes_variable(v: &[u8]) -> bool {
    let rest = &v[count(v, is_space)..];
    match rest.first() {
        Some(b',' | b'=' | b')') => true,
        Some(b'$') => !is_this(rest),
        _ => rest.starts_with(b"..."),
    }
}

fn comment_len(v: &[u8]) -> Option<usize> {
    let end = count(v, |c| !matches!(c, b'\r' | b'\n'));
    if end < v.len() {
        return Some(end);
    }
    (2..end.saturating_sub(1))
        .rev()
        .find(|&i| v[i..].starts_with(b"*/"))
}

fn tag_len(v: &[u8]) -> Option<usize> {
    let name_end = |i: usize| {
        let is_char = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'\\' | b'-');
        v.get(i)
            .filter(|c| c.is_ascii_alphabetic())
            .map(|_| i + count(&v[i..], is_char))
    };
    if v.get(1).is_some_and(u8::is_ascii_alphabetic) {
        let is_char = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'\\' | b'-');
        let colon = 2 + count(&v[2..], is_char);
        if colon > 2
            && v.get(colon) == Some(&b':')
            && let Some(end) = name_end(colon + 1)
        {
            return Some(end);
        }
    }
    name_end(1)
}

fn doctrine_tag_len(v: &[u8]) -> Option<usize> {
    if !v
        .get(1)
        .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'\\'))
    {
        return None;
    }
    let is_char = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b':' | b'\\');
    let end = 2 + count(&v[2..], is_char);
    let last = (2..end)
        .rev()
        .find(|&i| v[i].is_ascii_alphabetic() || v[i] == b'_')?;
    Some(last + count(&v[last..], |c| c.is_ascii_alphanumeric() || c == b'_'))
}

/// A string on one line.
fn quoted_len(v: &[u8]) -> Option<usize> {
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let mut e = 1;
    while let Some(c) = v.get(e) {
        if *c == v[0] {
            return Some(e + 1);
        }
        if is_break(c) {
            return None;
        }
        if *c == b'\\' {
            if v.get(e + 1).is_none_or(is_break) {
                return None;
            }
            e += 1;
        }
        e += 1;
    }
    None
}

/// A string over several lines, with "" for a quote in it.
fn doctrine_string_len(v: &[u8]) -> Option<usize> {
    let mut e = 1;
    while e < v.len() {
        if v[e..].starts_with(b"\"\"") {
            e += 1;
        } else if v[e] == b'"' {
            return Some(e + 1);
        }
        e += 1;
    }
    None
}

fn number_len(v: &[u8]) -> Option<(usize, Kind)> {
    // digits with single "_" between them
    let digits = |from: usize, accepts: fn(&u8) -> bool| {
        let mut e = from;
        while v.get(e).is_some_and(accepts)
            || e > from && v.get(e) == Some(&b'_') && v.get(e + 1).is_some_and(accepts)
        {
            e += 1;
        }
        e
    };
    let is_digit: fn(&u8) -> bool = u8::is_ascii_digit;
    let sign = usize::from(matches!(v[0], b'+' | b'-'));
    let whole = digits(sign, is_digit);
    let exponent = |from: usize| {
        if !matches!(v.get(from), Some(b'e' | b'E')) {
            return None;
        }
        let start = from + 1 + usize::from(matches!(v.get(from + 1), Some(b'+' | b'-')));
        Some(digits(start, is_digit)).filter(|&e| e > start)
    };
    if v.get(whole) == Some(&b'.') {
        let end = digits(whole + 1, is_digit);
        if whole > sign || end > whole + 1 {
            return Some((exponent(end).unwrap_or(end), Kind::Float));
        }
    }
    if whole == sign {
        return None;
    }
    if let Some(end) = exponent(whole) {
        return Some((end, Kind::Float));
    }
    let accepts: Option<fn(&u8) -> bool> = match v.get(sign + 1) {
        Some(b'b' | b'B') => Some(|c| matches!(c, b'0' | b'1')),
        Some(b'o' | b'O') => Some(|c| matches!(c, b'0'..=b'7')),
        Some(b'x' | b'X') => Some(u8::is_ascii_hexdigit),
        _ => None,
    };
    if let Some(accepts) = accepts.filter(|_| v[sign] == b'0') {
        let end = digits(sign + 2, accepts);
        if end > sign + 2 {
            return Some((end, Kind::Integer));
        }
    }
    Some((whole, Kind::Integer))
}

/// What a tag has after its name.
#[derive(Clone, Copy, PartialEq)]
enum Value {
    Generic,
    Doctrine,
    Invalid,
    Typed,
}

/// A parsed type from its first to its last token.
#[derive(Clone, Copy)]
struct Type {
    kind: TypeKind,
    start: usize,
    end: usize,
    /// Its index in Parser::names, arrays or lists, when it is one of these.
    slot: usize,
}

/// What a valid tag with a type has.
#[derive(Clone, Copy, Default)]
struct Typed {
    doc_type: Option<Type>,
    variable: Option<usize>,
    /// The first token after the type and the variable.
    rest: usize,
}

struct Tag {
    start: usize,
    end: usize,
    value: Value,
    typed: Typed,
    has_description: bool,
    /// The first and the next index in Parser::arrays and lists.
    arrays: (usize, usize),
    lists: (usize, usize),
}

/// Indexes of tokens.
struct Name {
    token: usize,
    start: usize,
    end: usize,
}

/// The methods return None where phpdoc-parser throws.
struct Parser<'a> {
    doc: &'a [u8],
    tokens: &'a [Token],
    i: usize,
    skips_eol: bool,
    names: Vec<Name>,
    /// Each "Foo[]" and its "Foo".
    arrays: Vec<(Type, Type)>,
    /// Unions and intersections.
    lists: Vec<(Type, Vec<Type>)>,
    tags: Vec<Tag>,
    typed: Typed,
    /// The "{" and "}" of array shapes.
    shapes: Vec<(usize, usize)>,
}

impl Parser<'_> {
    fn kind(&self) -> Kind {
        self.tokens[self.i].kind
    }

    fn is(&self, kinds: &[Kind]) -> bool {
        kinds.contains(&self.kind())
    }

    fn value(&self) -> &[u8] {
        self.value_at(self.i)
    }

    fn value_at(&self, i: usize) -> &[u8] {
        &self.doc[self.tokens[i].range.clone()]
    }

    fn skips(&self, kind: Kind) -> bool {
        kind == Kind::Space || self.skips_eol && kind == Kind::Eol
    }

    fn skip_irrelevant(&mut self) {
        while self.skips(self.kind()) && self.i + 1 < self.tokens.len() {
            self.i += 1;
        }
    }

    fn next(&mut self) {
        self.i = (self.i + 1).min(self.tokens.len() - 1);
        self.skip_irrelevant();
    }

    fn accept(&mut self, kind: Kind) -> bool {
        let found = self.kind() == kind;
        if found {
            self.next();
        }
        found
    }

    fn accept_value(&mut self, value: &[u8]) -> bool {
        let found = self.value() == value;
        if found {
            self.next();
        }
        found
    }

    fn consume(&mut self, kind: Kind) -> Option<()> {
        self.accept(kind).then_some(())
    }

    /// Goes back to where it was when parse fails.
    fn attempt<T>(&mut self, parse: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let (i, sizes) = (self.i, self.sizes());
        let result = parse(self);
        if result.is_none() {
            self.i = i;
            self.truncate(sizes);
        }
        result
    }

    fn sizes(&self) -> [usize; 5] {
        let (names, arrays) = (self.names.len(), self.arrays.len());
        let (lists, tags) = (self.lists.len(), self.tags.len());
        [names, arrays, lists, tags, self.shapes.len()]
    }

    fn truncate(&mut self, [names, arrays, lists, tags, shapes]: [usize; 5]) {
        self.names.truncate(names);
        self.arrays.truncate(arrays);
        self.lists.truncate(lists);
        self.tags.truncate(tags);
        self.shapes.truncate(shapes);
    }

    fn skip_lines_and_comments(&mut self) {
        self.accept(Kind::Comment);
        while self.accept(Kind::Eol) {
            self.accept(Kind::Comment);
        }
    }

    fn follows_space(&self) -> bool {
        self.i > 0 && self.tokens[self.i - 1].kind == Kind::Space
    }

    fn add_name(&mut self, token: usize) -> Type {
        self.names.push(Name {
            token,
            start: token,
            end: token,
        });
        Type {
            kind: TypeKind::Name,
            start: token,
            end: token,
            slot: self.names.len() - 1,
        }
    }

    /// The type of the tokens from start to the last one.
    fn node(&self, kind: TypeKind, start: usize) -> Type {
        Type {
            kind,
            start,
            end: self.last_token(),
            slot: 0,
        }
    }

    fn last_token(&self) -> usize {
        let mut end = self.i.saturating_sub(1);
        while end > 0 && self.skips(self.tokens[end].kind) {
            end -= 1;
        }
        end
    }

    /// Lets a type span from start to the last token.
    fn extend(&mut self, mut t: Type, start: usize) -> Type {
        (t.start, t.end) = (start, self.last_token());
        match t.kind {
            TypeKind::Name => {
                (self.names[t.slot].start, self.names[t.slot].end) = (t.start, t.end);
            }
            TypeKind::Array => self.arrays[t.slot].0 = t,
            TypeKind::Union | TypeKind::Intersection => self.lists[t.slot].0 = t,
            _ => {}
        }
        t
    }

    fn doc_tag(&self, tag: &Tag) -> DocTag {
        let range = |token: usize| self.tokens[token].range.clone();
        let arrays = &self.arrays[tag.arrays.0..tag.arrays.1];
        let first = arrays
            .iter()
            .min_by_key(|(array, _)| (array.start, usize::MAX - array.end));
        let array = first.map(|&(array, _)| {
            let is_member = |t: &Type| t.kind == TypeKind::Array && t.slot == array.slot;
            let union = self.lists[tag.lists.0..tag.lists.1]
                .iter()
                .find(|(list, members)| {
                    list.kind == TypeKind::Union && members.iter().any(is_member)
                });
            (self.doc_type(array), union.map(|&(t, _)| self.doc_type(t)))
        });
        DocTag {
            name: range(tag.start),
            end: range(tag.end).end,
            is_valid: tag.value != Value::Invalid,
            doc_type: tag.typed.doc_type.map(|t| self.doc_type(t)),
            variable: tag.typed.variable.map(range),
            has_description: tag.has_description,
            array,
        }
    }

    fn doc_type(&self, t: Type) -> DocType {
        let members: &[Type] = match t.kind {
            TypeKind::Array => std::slice::from_ref(&self.arrays[t.slot].1),
            TypeKind::Union | TypeKind::Intersection => &self.lists[t.slot].1,
            _ => &[],
        };
        DocType {
            kind: t.kind,
            range: self.tokens[t.start].range.start..self.tokens[t.end].range.end,
            text: self.print(t),
            members: members.iter().map(|&t| self.doc_type(t)).collect(),
        }
    }

    fn print(&self, t: Type) -> Vec<u8> {
        let is_relevant = |&i: &usize| {
            let kind = self.tokens[i].kind;
            !matches!(kind, Kind::Space | Kind::Eol | Kind::Comment)
        };
        let mut tokens: Vec<usize> = (t.start..=t.end).filter(is_relevant).collect();
        while self.is_in_parentheses(&tokens) {
            tokens = tokens[1..tokens.len() - 1].to_vec();
        }
        let mut out = Vec::new();
        let mut conditions = 0;
        let mut before = None;
        for (at, &token) in tokens.iter().enumerate() {
            let kind = self.tokens[token].kind;
            let next = tokens.get(at + 1).map(|&next| self.tokens[next].kind);
            let follows_type = matches!(
                before,
                Some(
                    Kind::Identifier
                        | Kind::This
                        | Kind::Variable
                        | Kind::CloseParen
                        | Kind::CloseAngle
                        | Kind::CloseSquare
                        | Kind::CloseCurly
                        | Kind::Integer
                        | Kind::SingleQuoted
                        | Kind::DoubleQuoted
                )
            );
            let value = self.value_at(token);
            let text: &[&[u8]] = match kind {
                Kind::Comma if is_closing(next) => &[],
                Kind::Comma => &[b", "],
                Kind::Nullable if follows_type && next != Some(Kind::Colon) => {
                    conditions += 1;
                    &[b" ? "]
                }
                Kind::Colon if conditions > 0 => {
                    conditions -= 1;
                    &[b" : "]
                }
                Kind::Colon => &[b": "],
                Kind::Identifier
                | Kind::This
                | Kind::Variable
                | Kind::Reference
                | Kind::Variadic
                    if follows_type =>
                {
                    &[b" ", value]
                }
                _ => &[value],
            };
            out.extend(text.concat());
            before = Some(kind);
        }
        if t.kind == TypeKind::Conditional {
            return [b"(", out.as_slice(), b")"].concat();
        }
        out
    }

    /// The first parenthesis belongs to the last one.
    fn is_in_parentheses(&self, tokens: &[usize]) -> bool {
        let mut depth = 0;
        for (at, &token) in tokens.iter().enumerate() {
            match self.tokens[token].kind {
                Kind::OpenParen => depth += 1,
                Kind::CloseParen => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return at > 0 && at == tokens.len() - 1;
            }
        }
        false
    }

    fn parse(&mut self) -> Option<()> {
        self.consume(Kind::OpenDoc)?;
        self.accept(Kind::Eol);
        while !self.is(&[Kind::CloseDoc]) {
            let value = self.child();
            let has_line = self.accept(Kind::Eol);
            if !has_line && !matches!(value, Some(Value::Generic | Value::Doctrine)) {
                break;
            }
        }
        // the whole comment is one invalid tag without its end
        self.consume(Kind::CloseDoc)
    }

    /// A tag or, with None, a text.
    fn child(&mut self) -> Option<Value> {
        let start = self.i;
        let [_, arrays, lists, ..] = self.sizes();
        let value = if self.accept(Kind::Tag) {
            let tag = self.value_at(start).to_vec();
            self.typed = Typed::default();
            self.tag_value(|p| p.value_of(&tag))
        } else if self.accept(Kind::DoctrineTag) {
            self.tag_value(Self::doctrine_value)
        } else {
            self.text();
            return None;
        };
        let typed = match value {
            Value::Typed => std::mem::take(&mut self.typed),
            _ => Typed::default(),
        };
        let is_text = |t: &Token| !matches!(t.kind, Kind::Space | Kind::Eol);
        let rest = self.tokens.get(typed.rest..self.i);
        self.tags.push(Tag {
            start,
            end: self.last_token(),
            value,
            typed,
            has_description: typed.rest > 0 && rest.is_some_and(|rest| rest.iter().any(is_text)),
            arrays: (arrays, self.arrays.len()),
            lists: (lists, self.lists.len()),
        });
        Some(value)
    }

    fn tag_value(&mut self, parse: impl FnOnce(&mut Self) -> Option<Value>) -> Value {
        self.attempt(parse).unwrap_or_else(|| {
            self.text();
            Value::Invalid
        })
    }

    fn join_until(&mut self, kinds: &[Kind]) -> bool {
        let start = self.i;
        let had_space = self.follows_space();
        while !self.is(kinds) {
            self.i += 1;
        }
        had_space || self.i > start
    }

    fn text(&mut self) {
        let mut end = None;
        loop {
            let has_text = self.join_until(&[Kind::Eol, Kind::CloseDoc, Kind::End]);
            if self.is(&[Kind::End]) {
                break;
            }
            let at = self.i;
            if end.is_none() || has_text {
                end = Some(at);
            }
            self.next();
            if self.is(&[Kind::Tag, Kind::DoctrineTag, Kind::CloseDoc, Kind::End]) {
                break;
            }
        }
        self.i = end.unwrap_or(self.i);
    }

    fn text_after_doctrine_tag(&mut self) {
        let mut end = None;
        loop {
            let has_text = self.join_until(&[
                Kind::Tag,
                Kind::DoctrineTag,
                Kind::Eol,
                Kind::CloseDoc,
                Kind::End,
            ]);
            if !self.is(&[Kind::Eol, Kind::CloseDoc]) {
                if !self.follows_space() || self.is(&[Kind::Tag]) && !self.starts_tag() {
                    return self.text();
                }
                break;
            }
            let at = self.i;
            if end.is_none() || has_text {
                end = Some(at);
            }
            self.next();
            if self.is(&[Kind::Tag, Kind::DoctrineTag, Kind::CloseDoc, Kind::End]) {
                break;
            }
        }
        self.i = end.unwrap_or(self.i);
    }

    /// The tag after a text on the same line is one of its own.
    fn starts_tag(&mut self) -> bool {
        let (start, sizes) = (self.i, self.sizes());
        let value = self.child();
        self.i = start;
        self.truncate(sizes);
        match value {
            Some(Value::Generic | Value::Doctrine) => true,
            Some(Value::Invalid) => {
                self.next();
                let has_arguments = self.is(&[Kind::OpenParen]);
                self.i = start;
                has_arguments
            }
            _ => false,
        }
    }

    /// A description that needs a space before it.
    fn separate_text(&mut self) -> Option<()> {
        if self.is(&[Kind::Union, Kind::Intersection])
            || !self.is(&[Kind::Eol, Kind::CloseDoc, Kind::End]) && !self.follows_space()
        {
            return None;
        }
        self.text();
        Some(())
    }

    fn value_of(&mut self, tag: &[u8]) -> Option<Value> {
        match tag {
            b"@param" | b"@phpstan-param" | b"@psalm-param" | b"@phan-param" => {
                let mut doc_type = None;
                if !self.is(&[Kind::Reference, Kind::Variadic, Kind::Variable]) {
                    doc_type = Some(self.parse_type()?);
                }
                self.accept(Kind::Reference);
                self.accept(Kind::Variadic);
                let variable = Some(self.i);
                self.consume(Kind::Variable)?;
                self.typed = Typed {
                    doc_type,
                    variable,
                    rest: self.i,
                };
                self.text();
            }
            b"@param-immediately-invoked-callable"
            | b"@phpstan-param-immediately-invoked-callable"
            | b"@param-later-invoked-callable"
            | b"@phpstan-param-later-invoked-callable"
            | b"@pure-unless-callable-is-impure"
            | b"@phpstan-pure-unless-callable-is-impure"
            | b"@pure-unless-parameter-passed"
            | b"@phpstan-pure-unless-parameter-passed" => {
                self.consume(Kind::Variable)?;
                self.text();
            }
            b"@param-closure-this"
            | b"@phpstan-param-closure-this"
            | b"@param-out"
            | b"@phpstan-param-out"
            | b"@psalm-param-out"
            | b"@property"
            | b"@property-read"
            | b"@property-write"
            | b"@phpstan-property"
            | b"@phpstan-property-read"
            | b"@phpstan-property-write"
            | b"@psalm-property"
            | b"@psalm-property-read"
            | b"@psalm-property-write"
            | b"@phan-property"
            | b"@phan-property-read"
            | b"@phan-property-write" => {
                self.parse_type()?;
                self.consume(Kind::Variable)?;
                self.text();
            }
            b"@var" | b"@phpstan-var" | b"@psalm-var" | b"@phan-var" => {
                let doc_type = Some(self.parse_type()?);
                let variable = Some(self.i);
                let has_variable = self.accept(Kind::Variable) || self.accept(Kind::This);
                self.typed = Typed {
                    doc_type,
                    variable: variable.filter(|_| has_variable),
                    rest: self.i,
                };
                if has_variable {
                    self.text();
                } else {
                    self.separate_text()?;
                }
            }
            b"@return"
            | b"@phpstan-return"
            | b"@psalm-return"
            | b"@phan-return"
            | b"@phan-real-return"
            | b"@throws"
            | b"@phpstan-throws"
            | b"@mixin"
            | b"@phan-mixin"
            | b"@psalm-require-extends"
            | b"@phpstan-require-extends"
            | b"@psalm-require-implements"
            | b"@phpstan-require-implements"
            | b"@psalm-inheritors"
            | b"@phpstan-sealed"
            | b"@phpstan-this-out"
            | b"@phpstan-self-out"
            | b"@psalm-this-out"
            | b"@psalm-self-out" => {
                self.typed = Typed {
                    doc_type: Some(self.parse_type()?),
                    variable: None,
                    rest: self.i,
                };
                self.separate_text()?;
            }
            b"@deprecated" => self.text(),
            b"@method" | b"@phpstan-method" | b"@psalm-method" | b"@phan-method" => {
                self.method()?;
            }
            b"@template"
            | b"@phpstan-template"
            | b"@psalm-template"
            | b"@phan-template"
            | b"@template-covariant"
            | b"@phpstan-template-covariant"
            | b"@psalm-template-covariant"
            | b"@template-contravariant"
            | b"@phpstan-template-contravariant"
            | b"@psalm-template-contravariant" => {
                self.template()?;
                self.separate_text()?;
            }
            b"@extends"
            | b"@phpstan-extends"
            | b"@phan-extends"
            | b"@phan-inherits"
            | b"@template-extends"
            | b"@implements"
            | b"@phpstan-implements"
            | b"@template-implements"
            | b"@use"
            | b"@phpstan-use"
            | b"@template-use" => {
                let name = self.i;
                self.consume(Kind::Identifier)?;
                self.add_name(name);
                self.generic()?;
                self.separate_text()?;
            }
            b"@phpstan-type" | b"@psalm-type" | b"@phan-type" => {
                self.consume(Kind::Identifier)?;
                self.accept(Kind::Equal);
                let alias = self.attempt(|p| {
                    p.parse_type()?;
                    p.is(&[Kind::CloseDoc, Kind::Eol]).then_some(())
                });
                if alias.is_none() {
                    self.text();
                }
            }
            b"@phpstan-import-type" | b"@psalm-import-type" => {
                self.consume(Kind::Identifier)?;
                if !self.accept_value(b"from") {
                    return None;
                }
                let name = self.i;
                self.consume(Kind::Identifier)?;
                self.add_name(name);
                if self.accept_value(b"as") {
                    self.consume(Kind::Identifier)?;
                }
            }
            b"@phpstan-assert"
            | b"@phpstan-assert-if-true"
            | b"@phpstan-assert-if-false"
            | b"@psalm-assert"
            | b"@psalm-assert-if-true"
            | b"@psalm-assert-if-false"
            | b"@phan-assert"
            | b"@phan-assert-if-true"
            | b"@phan-assert-if-false" => {
                self.accept(Kind::Negated);
                self.accept(Kind::Equal);
                self.parse_type()?;
                if !self.accept(Kind::This) {
                    self.consume(Kind::Variable)?;
                }
                if self.accept(Kind::Arrow) {
                    self.consume(Kind::Identifier)?;
                    if self.accept(Kind::OpenParen) {
                        self.consume(Kind::CloseParen)?;
                    }
                }
                self.text();
            }
            _ if self.is(&[Kind::OpenParen]) => return self.doctrine_value(),
            _ => {
                self.text_after_doctrine_tag();
                return Some(Value::Generic);
            }
        }
        Some(Value::Typed)
    }

    fn method(&mut self) -> Option<()> {
        let mut result = self.parse_type()?;
        let is_static = result.kind == TypeKind::Name && self.value_at(result.start) == b"static";
        if is_static {
            result = self.parse_type()?;
        }
        if !self.accept(Kind::Identifier) {
            // it was the name of the method
            if result.kind != TypeKind::Name {
                return None;
            }
            self.names.truncate(result.slot);
        }
        if self.accept(Kind::OpenAngle) {
            loop {
                self.template()?;
                if !self.accept(Kind::Comma) {
                    break;
                }
            }
            self.consume(Kind::CloseAngle)?;
        }
        self.consume(Kind::OpenParen)?;
        if !self.is(&[Kind::CloseParen]) {
            loop {
                if self.is(&[Kind::Identifier, Kind::OpenParen, Kind::Nullable]) {
                    self.parse_type()?;
                }
                self.accept(Kind::Reference);
                self.accept(Kind::Variadic);
                self.consume(Kind::Variable)?;
                if self.accept(Kind::Equal) {
                    self.constant(false)?;
                }
                if !self.accept(Kind::Comma) {
                    break;
                }
            }
        }
        self.consume(Kind::CloseParen)?;
        self.text();
        Some(())
    }

    fn template(&mut self) -> Option<()> {
        self.consume(Kind::Identifier)?;
        if self.accept_value(b"of") || self.accept_value(b"as") {
            self.parse_type()?;
        }
        if self.accept_value(b"super") {
            self.parse_type()?;
        }
        if self.accept_value(b"=") {
            self.parse_type()?;
        }
        Some(())
    }

    fn doctrine_value(&mut self) -> Option<Value> {
        self.doctrine_arguments(false)?;
        self.text_after_doctrine_tag();
        Some(Value::Doctrine)
    }

    fn doctrine_arguments(&mut self, is_nested: bool) -> Option<()> {
        if !self.is(&[Kind::OpenParen]) {
            return Some(());
        }
        self.skips_eol |= !is_nested;
        let arguments = self.doctrine_list(Kind::CloseParen, Self::doctrine_argument);
        self.skips_eol &= is_nested;
        arguments?;
        self.consume(Kind::CloseParen)
    }

    /// The items between brackets, up to the closing one.
    fn doctrine_list(&mut self, close: Kind, item: fn(&mut Self) -> Option<()>) -> Option<()> {
        self.next();
        while !self.is(&[close]) {
            item(self)?;
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        Some(())
    }

    fn doctrine_argument(&mut self) -> Option<()> {
        let named = self.attempt(|p| {
            if !p.accept(Kind::Identifier) {
                p.doctrine_string()?;
            }
            p.consume(Kind::Equal)?;
            p.doctrine_argument_value()
        });
        named.or_else(|| self.doctrine_argument_value())
    }

    fn doctrine_string(&mut self) -> Option<()> {
        let start = self.i;
        while self.accept(Kind::DoubleQuoted) || self.accept(Kind::DoctrineString) {}
        (self.i > start).then_some(())
    }

    fn doctrine_argument_value(&mut self) -> Option<()> {
        if self.accept(Kind::Tag) || self.accept(Kind::DoctrineTag) {
            return self.doctrine_arguments(true);
        }
        if self.is(&[Kind::OpenCurly]) {
            self.doctrine_list(Kind::CloseCurly, Self::doctrine_item)?;
            return self.consume(Kind::CloseCurly);
        }
        if self.identifier().is_some() {
            return Some(());
        }
        let is_array = self.constant(true)?;
        (!is_array).then_some(())
    }

    /// A name that is no "Foo::BAR"
    fn identifier(&mut self) -> Option<Type> {
        let start = self.i;
        self.attempt(|p| {
            p.consume(Kind::Identifier)?;
            (p.kind() != Kind::DoubleColon).then_some(())
        })?;
        Some(self.add_name(start))
    }

    fn doctrine_item(&mut self) -> Option<()> {
        let keyed = self.attempt(|p| {
            if !p.accept(Kind::Integer)
                && !p.accept(Kind::SingleQuoted)
                && p.doctrine_string().is_none()
                && p.identifier().is_none()
            {
                if !p.is(&[Kind::Identifier]) {
                    return None;
                }
                // "array(...)" is no key
                p.constant(true).filter(|is_array| !is_array)?;
            }
            if !p.accept(Kind::Equal) {
                p.consume(Kind::Colon)?;
            }
            p.doctrine_argument_value()
        });
        keyed.or_else(|| self.doctrine_argument_value())
    }

    fn parse_type(&mut self) -> Option<Type> {
        let start = self.i;
        if self.accept(Kind::Nullable) {
            self.atomic()?;
            return Some(self.node(TypeKind::Nullable, start));
        }
        let t = self.atomic()?;
        let on_next_line = self.attempt(|p| {
            p.skip_lines_and_comments();
            p.members(t)
        });
        let t = match on_next_line {
            Some(list) => list,
            None if self.is(&[Kind::Union, Kind::Intersection]) => self.members(t)?,
            None => t,
        };
        Some(self.extend(t, start))
    }

    /// The rest of a union or intersection.
    fn members(&mut self, first: Type) -> Option<Type> {
        let separator = self.kind();
        if !self.is(&[Kind::Union, Kind::Intersection]) {
            return None;
        }
        let mut members = vec![first];
        while self.accept(separator) {
            members.push(self.atomic()?);
            let end = self.i;
            self.skip_lines_and_comments();
            if self.kind() != separator {
                self.i = end;
                break;
            }
        }
        Some(self.add_list(separator, members))
    }

    fn add_list(&mut self, separator: Kind, members: Vec<Type>) -> Type {
        let kind = match separator {
            Kind::Union => TypeKind::Union,
            _ => TypeKind::Intersection,
        };
        let list = Type {
            slot: self.lists.len(),
            ..self.node(kind, members[0].start)
        };
        self.lists.push((list, members));
        list
    }

    fn sub_type(&mut self) -> Option<Type> {
        let start = self.i;
        if self.accept(Kind::Nullable) {
            self.atomic()?;
            return Some(self.node(TypeKind::Nullable, start));
        }
        if self.accept(Kind::Variable) {
            if self.value() != b"is" {
                return None;
            }
            self.conditional()?;
            return Some(self.node(TypeKind::Conditional, start));
        }
        let mut t = self.atomic()?;
        if self.value() == b"is" {
            self.conditional()?;
            return Some(self.node(TypeKind::Conditional, start));
        }
        self.skip_lines_and_comments();
        let separator = self.kind();
        if self.is(&[Kind::Union, Kind::Intersection]) {
            let mut members = vec![t];
            while self.accept(separator) {
                self.skip_lines_and_comments();
                members.push(self.atomic()?);
                self.skip_lines_and_comments();
            }
            t = self.add_list(separator, members);
        }
        Some(self.extend(t, start))
    }

    /// "is [not] A ? B : C"
    fn conditional(&mut self) -> Option<()> {
        self.consume(Kind::Identifier)?;
        if self.value() == b"not" {
            self.consume(Kind::Identifier)?;
        }
        self.parse_type()?;
        self.skip_lines_and_comments();
        self.consume(Kind::Nullable)?;
        self.skip_lines_and_comments();
        self.parse_type()?;
        self.skip_lines_and_comments();
        self.consume(Kind::Colon)?;
        self.skip_lines_and_comments();
        self.sub_type()?;
        Some(())
    }

    fn atomic(&mut self) -> Option<Type> {
        let start = self.i;
        if self.accept(Kind::OpenParen) {
            self.skip_lines_and_comments();
            let t = self.sub_type()?;
            self.skip_lines_and_comments();
            self.consume(Kind::CloseParen)?;
            let t = self.offsets(t, start);
            return Some(self.extend(t, start));
        }
        let Some(name) = self.identifier() else {
            return self.this_or_constant(start);
        };
        let t = match self.kind() {
            Kind::OpenAngle => {
                if self.is_html() {
                    return Some(name);
                }
                if self.attempt(|p| p.callable(true)).is_some() {
                    self.node(TypeKind::Callable, start)
                } else {
                    self.generic()?;
                    let t = self.node(TypeKind::Generic, start);
                    self.offsets(t, start)
                }
            }
            Kind::OpenParen => match self.attempt(|p| p.callable(false)) {
                Some(()) => self.node(TypeKind::Callable, start),
                None => name,
            },
            _ => self.shape_or_offsets(name)?,
        };
        Some(self.extend(t, start))
    }

    fn this_or_constant(&mut self, start: usize) -> Option<Type> {
        let kind = if self.accept(Kind::This) {
            TypeKind::This
        } else {
            if self.constant(false)? {
                return None;
            }
            TypeKind::Constant
        };
        let t = self.node(kind, start);
        Some(self.offsets(t, start))
    }

    fn shape_or_offsets(&mut self, name: Type) -> Option<Type> {
        let start = name.start;
        let is_object = self.value_at(start) == b"object";
        let is_array = matches!(
            self.value_at(start),
            b"array" | b"list" | b"non-empty-array" | b"non-empty-list"
        );
        if self.is(&[Kind::OpenCurly]) && !self.follows_space() && (is_object || is_array) {
            let has_key = self.value_at(start) == b"array";
            let open = self.i;
            self.shape(is_array, has_key)?;
            if is_array {
                let is_close = |&i: &usize| self.tokens[i].kind == Kind::CloseCurly;
                self.shapes
                    .push((open, (open..self.i).rev().find(is_close)?));
            }
            let kind = [TypeKind::ObjectShape, TypeKind::Shape][usize::from(is_array)];
            let t = self.node(kind, start);
            return Some(self.offsets(t, start));
        }
        Some(self.offsets(name, start))
    }

    /// The text goes on with "<b>...</b>"
    fn is_html(&mut self) -> bool {
        let start = self.i;
        self.next();
        let name = self.value().to_vec();
        let is_tag = self.accept(Kind::Identifier) && self.accept(Kind::CloseAngle);
        let end_tag = [b"/", name.as_slice(), b">"].concat();
        let contains =
            |v: &[u8], part: &[u8]| v.windows(part.len()).any(|candidate| candidate == part);
        let mut found = false;
        while is_tag && !found && !self.is(&[Kind::End]) {
            let opens = self.accept(Kind::OpenAngle);
            found = opens && contains(self.value(), &end_tag)
                || self.value().ends_with(&[b"<", end_tag.as_slice()].concat());
            if !self.is(&[Kind::End]) {
                self.next();
            }
        }
        self.i = start;
        found
    }

    fn generic(&mut self) -> Option<()> {
        self.consume(Kind::OpenAngle)?;
        self.skip_lines_and_comments();
        let mut is_first = true;
        while is_first || self.accept(Kind::Comma) {
            self.skip_lines_and_comments();
            if !is_first && self.is(&[Kind::CloseAngle]) {
                break;
            }
            is_first = false;
            if !self.accept(Kind::Wildcard) {
                if !self.accept_value(b"contravariant") {
                    self.accept_value(b"covariant");
                }
                self.parse_type()?;
            }
            self.skip_lines_and_comments();
        }
        self.consume(Kind::CloseAngle)
    }

    /// "<T of A>(A, B $b): C" after the name
    fn callable(&mut self, has_templates: bool) -> Option<()> {
        if has_templates {
            self.consume(Kind::OpenAngle)?;
            let mut is_first = true;
            while is_first || self.accept(Kind::Comma) {
                self.skip_lines_and_comments();
                if !is_first && self.is(&[Kind::CloseAngle]) {
                    break;
                }
                is_first = false;
                self.template()?;
                self.skip_lines_and_comments();
            }
            self.consume(Kind::CloseAngle)?;
        }
        self.consume(Kind::OpenParen)?;
        self.skip_lines_and_comments();
        while !self.is(&[Kind::CloseParen]) {
            self.parse_type()?;
            self.accept(Kind::Reference);
            self.accept(Kind::Variadic);
            self.accept(Kind::Variable);
            self.accept(Kind::Equal);
            self.skip_lines_and_comments();
            if !self.accept(Kind::Comma) {
                break;
            }
            self.skip_lines_and_comments();
        }
        self.consume(Kind::CloseParen)?;
        self.consume(Kind::Colon)?;
        let start = self.i;
        let t = self.callable_result()?;
        self.extend(t, start);
        Some(())
    }

    fn callable_result(&mut self) -> Option<Type> {
        let start = self.i;
        if self.accept(Kind::Nullable) {
            self.atomic()?;
            return Some(self.node(TypeKind::Nullable, start));
        }
        if self.accept(Kind::OpenParen) {
            let t = self.sub_type()?;
            self.consume(Kind::CloseParen)?;
            return Some(self.offsets(t, start));
        }
        let Some(name) = self.identifier() else {
            return self.this_or_constant(start);
        };
        if self.is(&[Kind::OpenAngle]) {
            self.generic()?;
            let t = self.node(TypeKind::Generic, start);
            return Some(self.offsets(t, start));
        }
        self.shape_or_offsets(name)
    }

    /// "[]" and "[offset]", any number of them
    fn offsets(&mut self, mut t: Type, start: usize) -> Type {
        while self.is(&[Kind::OpenSquare]) {
            let can_be_offset = !self.follows_space();
            let mut is_array = true;
            let offset = self.attempt(|p| {
                p.consume(Kind::OpenSquare)?;
                if can_be_offset && !p.is(&[Kind::CloseSquare]) {
                    p.parse_type()?;
                    is_array = false;
                }
                p.consume(Kind::CloseSquare)
            });
            if offset.is_none() {
                break;
            }
            if is_array {
                let array = Type {
                    slot: self.arrays.len(),
                    ..self.node(TypeKind::Array, start)
                };
                self.arrays.push((array, t));
                t = array;
            } else {
                t = self.node(TypeKind::Offset, start);
            }
        }
        t
    }

    fn shape(&mut self, is_array: bool, has_key: bool) -> Option<()> {
        self.consume(Kind::OpenCurly)?;
        loop {
            self.skip_lines_and_comments();
            if self.accept(Kind::CloseCurly) {
                return Some(());
            }
            if is_array && self.accept(Kind::Variadic) {
                self.skip_lines_and_comments();
                if self.is(&[Kind::OpenAngle]) {
                    self.unsealed_type(has_key)?;
                    self.skip_lines_and_comments();
                }
                self.accept(Kind::Comma);
                break;
            }
            let keyed = self.attempt(|p| {
                p.shape_key(is_array)?;
                p.accept(Kind::Nullable);
                p.consume(Kind::Colon)?;
                p.parse_type()
            });
            if keyed.is_none() {
                if !is_array {
                    return None;
                }
                self.parse_type()?;
            }
            self.skip_lines_and_comments();
            if !self.accept(Kind::Comma) {
                break;
            }
            if is_array {
                self.accept(Kind::Comment);
            }
        }
        self.skip_lines_and_comments();
        self.consume(Kind::CloseCurly)
    }

    fn unsealed_type(&mut self, has_key: bool) -> Option<()> {
        self.consume(Kind::OpenAngle)?;
        self.skip_lines_and_comments();
        self.parse_type()?;
        self.skip_lines_and_comments();
        if has_key && self.accept(Kind::Comma) {
            self.skip_lines_and_comments();
            self.parse_type()?;
            self.skip_lines_and_comments();
        }
        self.consume(Kind::CloseAngle)
    }

    fn shape_key(&mut self, is_array: bool) -> Option<()> {
        if is_array && self.accept(Kind::Integer)
            || self.accept(Kind::SingleQuoted)
            || self.accept(Kind::DoubleQuoted)
        {
            return Some(());
        }
        self.consume(Kind::Identifier)?;
        if is_array && self.accept(Kind::DoubleColon) {
            self.consume(Kind::Identifier)?;
        }
        Some(())
    }

    /// Tells whether the constant expression is an array.
    fn constant(&mut self, is_doctrine: bool) -> Option<bool> {
        let start = self.i;
        if self.accept(Kind::Float) || self.accept(Kind::Integer) {
            return Some(false);
        }
        if is_doctrine && self.doctrine_string().is_some()
            || !is_doctrine && (self.accept(Kind::SingleQuoted) || self.accept(Kind::DoubleQuoted))
        {
            return Some(false);
        }
        if self.accept(Kind::OpenSquare) {
            return self.constant_array(Kind::CloseSquare, is_doctrine);
        }
        self.consume(Kind::Identifier)?;
        match self.value_at(start).to_ascii_lowercase().as_slice() {
            b"true" | b"false" | b"null" => return Some(false),
            b"array" => {
                self.consume(Kind::OpenParen)?;
                return self.constant_array(Kind::CloseParen, is_doctrine);
            }
            _ => {}
        }
        if self.accept(Kind::DoubleColon) {
            // "A*_B" mixes names and wildcards
            let mut last = None;
            loop {
                if last != Some(Kind::Identifier) && self.accept(Kind::Identifier) {
                    last = Some(Kind::Identifier);
                } else if last != Some(Kind::Wildcard) && self.accept(Kind::Wildcard) {
                    last = Some(Kind::Wildcard);
                    if self.follows_space() {
                        break;
                    }
                } else {
                    break;
                }
            }
            last?;
        }
        Some(false)
    }

    fn constant_array(&mut self, close: Kind, is_doctrine: bool) -> Option<bool> {
        if self.accept(close) {
            return Some(true);
        }
        loop {
            self.constant(is_doctrine)?;
            if self.accept(Kind::DoubleArrow) {
                self.constant(is_doctrine)?;
            }
            if !self.accept(Kind::Comma) || self.is(&[close]) {
                break;
            }
        }
        self.consume(close)?;
        Some(true)
    }
}
