use std::cell::Cell;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns an inline "@var" doc comment into an assert() call.
#[derive(Clone, Copy, Default)]
pub struct RequireExplicitAssertion {
    /// Also asserts "int<0, 5>", "positive-int" and the like.
    pub integer_ranges: bool,
    /// Also asserts "non-empty-string", "numeric-string" and the like.
    pub advanced_string_types: bool,
}

impl Fixer for RequireExplicitAssertion {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/RequireExplicitAssertionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// The assert() calls it adds fail where the annotation was wrong.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("enableIntegerRanges").and_then(Value::as_bool) {
            rule.integer_ranges = v;
        }
        if let Some(v) = options
            .get("enableAdvancedStringTypes")
            .and_then(Value::as_bool)
        {
            rule.advanced_string_types = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let src = s.render();
        let crashed = Cell::new(false);
        let changed = fix_file(s, |f| self.process(f, &crashed));
        if crashed.get() {
            if changed {
                s.replace_range(0, s.len() - 1, lex(&src));
            }
            return false;
        }
        changed
    }
}

impl RequireExplicitAssertion {
    fn process(&self, f: &PhpcsFixer, crashed: &Cell<bool>) {
        let mut scopes = None;
        for open in 0..f.len() {
            if crashed.get() {
                return;
            }
            if !is_doc_open(f, open) {
                continue;
            }
            let close = doc_close(f, open);
            let Some(code) = first_on_next_line(f, close)
                .filter(|&code| is_code(f, code))
                .or_else(|| first_on_previous_line(f, open).filter(|&code| is_code(f, code)))
            else {
                continue;
            };
            for a in var_annotations(f, open, close).iter().rev() {
                let Some(typ) = &a.typ else {
                    continue;
                };
                if a.variable.is_empty() || !self.is_valid(typ) {
                    continue;
                }
                let Some(assertion) = self.create_assert(&a.variable, typ) else {
                    continue;
                };
                let scopes = scopes.get_or_insert_with(|| f.function_scopes());
                let (add, indentation) = match target(f, code, &a.variable, open, scopes) {
                    Target::None => continue,
                    // upstream passes null to ScopeHelper::isInSameScope and the
                    // TypeError leaves the whole file unfixed
                    Target::Crash => {
                        crashed.set(true);
                        return;
                    }
                    Target::At(add, indentation) => (add, indentation),
                };
                f.changeset(|| {
                    f.remove(a.start..a.end + 1);
                    let useful = (open + 1..close).any(|i| {
                        let v = f.text(i);
                        let v = trim(&v);
                        !v.is_empty() && v != b"*"
                    });
                    let is_eol = |i: usize| f.kind(i) == Kind::Whitespace && f.content(i) == f.eol;
                    let before = (0..open).rev().find(|&i| is_eol(i));
                    let after = (close + 1..f.len()).find(|&i| is_eol(i));
                    if !useful && let Some(after) = after {
                        f.remove(before.map_or(0, |b| b + 1)..after + 1);
                    }
                    match after {
                        Some(after) if add < close && after + 1 < f.len() => {
                            let v = [&indentation, assertion.as_bytes(), f.eol].concat();
                            f.add_before(after + 1, &v);
                        }
                        _ => f.add(add, &[f.eol, &indentation, assertion.as_bytes()].concat()),
                    }
                });
            }
        }
    }
}

enum Target {
    None,
    /// No semicolon in the same scope.
    Crash,
    /// The token the assertion goes after, and its indentation.
    At(usize, Vec<u8>),
}

fn target(
    f: &PhpcsFile,
    code: usize,
    variable: &str,
    open: usize,
    scopes: &[Option<usize>],
) -> Target {
    let variable = variable.as_bytes();
    let semicolon =
        |from: usize| match (from..f.len()).find(|&i| f.is(i, b";") && scopes[i] == scopes[code]) {
            Some(i) => Target::At(i, f.indentation(open)),
            None => Target::Crash,
        };
    if f.is_variable(code) {
        if !f.is(f.next_effective(code + 1), b"=") || f.content(code) != variable {
            return Target::None;
        }
        return semicolon(code + 1);
    }
    if f.is_keyword(code, b"list") {
        let paren = f.next_effective(code + 1);
        let Some(close) = paren.filter(|&p| f.is(p, b"(")).and_then(|p| f.closer(p)) else {
            return Target::None;
        };
        if find_variable(f, variable, paren.unwrap_or(0) + 1, close).is_none() {
            return Target::None;
        }
        return semicolon(code + 1);
    }
    if f.opens_short_array(code) {
        let Some(close) = f.closer(code) else {
            return Target::None;
        };
        if !f.is(f.next_effective(close + 1), b"=")
            || find_variable(f, variable, code + 1, close).is_none()
        {
            return Target::None;
        }
        return semicolon(close + 1);
    }
    let Some(paren) = f.next_effective(code + 1).filter(|&p| f.is(p, b"(")) else {
        return Target::None;
    };
    let Some(close) = f.closer(paren) else {
        return Target::None;
    };
    if f.is_keyword(code, b"while") {
        let v = find_variable(f, variable, paren + 1, close);
        if !v.is_some_and(|v| f.is(f.next_effective(v + 1), b"=")) {
            return Target::None;
        }
    } else {
        let is_as = (paren + 1..close).find(|&i| f.is_keyword(i, b"as"));
        if !is_as.is_some_and(|is_as| find_variable(f, variable, is_as + 1, close).is_some()) {
            return Target::None;
        }
    }
    let opener = f.next_effective(close + 1);
    if !f.is(opener, b"{") && !f.is(opener, b":") {
        return Target::None;
    }
    Target::At(
        opener.unwrap_or(0),
        [f.indentation(code).as_slice(), b"    "].concat(),
    )
}

fn find_variable(f: &PhpcsFile, name: &[u8], start: usize, end: usize) -> Option<usize> {
    (start..end).find(|&i| f.is_variable(i) && f.content(i) == name)
}

fn is_code(f: &PhpcsFile, i: usize) -> bool {
    f.is_variable(i)
        || f.is_any_keyword(i, &[b"foreach", b"while", b"list"])
        || f.opens_short_array(i)
}

fn is_doc_open(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::DocComment
        && f.orig(i).starts_with(b"/**")
        && (i == 0 || f.kind(i - 1) != Kind::DocComment)
}

fn doc_close(f: &PhpcsFile, open: usize) -> usize {
    let mut close = open;
    while close + 1 < f.len() && f.kind(close + 1) == Kind::DocComment {
        close += 1;
    }
    close
}

/// Go's strings.TrimSpace(v) == "".
fn is_blank(v: &[u8]) -> bool {
    std::str::from_utf8(v).is_ok_and(|v| v.chars().all(char::is_whitespace))
}

/// T_WHITESPACE or T_DOC_COMMENT_WHITESPACE.
fn is_whitespace(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Whitespace
        || f.kind(i) == Kind::DocComment && !f.orig(i).is_empty() && is_blank(f.orig(i))
}

fn is_newline(f: &PhpcsFile, i: usize) -> bool {
    is_whitespace(f, i) && f.content(i) == f.eol
}

/// TokenHelper::findFirstNonWhitespaceOnNextLine.
fn first_on_next_line(f: &PhpcsFile, i: usize) -> Option<usize> {
    let nl = (i..f.len()).find(|&j| is_newline(f, j))?;
    let next = (nl + 1..f.len()).find(|&j| !is_whitespace(f, j))?;
    (f.line(i) + 1 == f.line(next)).then_some(next)
}

/// TokenHelper::findFirstNonWhitespaceOnPreviousLine.
fn first_on_previous_line(f: &PhpcsFile, i: usize) -> Option<usize> {
    let nl = (0..=i).rev().find(|&j| is_newline(f, j))?;
    let next = match (0..nl).rev().find(|&j| is_newline(f, j)) {
        Some(before) => before + 1,
        None => 1,
    };
    let next = (next..f.len()).find(|&j| !is_whitespace(f, j))?;
    (f.line(i) == f.line(next) + 1).then_some(next)
}

/// A "@var" annotation and its tokens; typ is None when it is invalid.
struct Annotation {
    start: usize,
    end: usize,
    variable: String,
    typ: Option<Type>,
}

/// AnnotationHelper::getAnnotations(..., '@var') of the doc comment.
fn var_annotations(f: &PhpcsFile, open: usize, close: usize) -> Vec<Annotation> {
    let tags: Vec<usize> = (open + 1..close)
        .filter(|&i| f.orig(i).starts_with(b"@"))
        .collect();
    let mut out = Vec::new();
    for (n, &tag) in tags.iter().enumerate() {
        if f.orig(tag) != b"@var" {
            continue;
        }
        let limit = tags.get(n + 1).copied().unwrap_or(close);
        let end = (tag + 1..limit)
            .rev()
            .find(|&i| is_doc_string(f, i))
            .unwrap_or(tag);
        let value = if tag + 2 < limit && is_whitespace(f, tag + 1) && is_doc_string(f, tag + 2) {
            f.orig(tag + 2)
        } else {
            b""
        };
        let (typ, variable) = if value.is_empty() {
            (None, String::new())
        } else {
            parse_var_value(value)
        };
        out.push(Annotation {
            start: tag,
            end,
            variable,
            typ,
        });
    }
    out
}

fn is_doc_string(f: &PhpcsFile, i: usize) -> bool {
    let v = f.orig(i);
    f.kind(i) == Kind::DocComment
        && !is_blank(v)
        && v != b"*"
        && !v.starts_with(b"@")
        && !v.starts_with(b"/**")
        && !v.ends_with(b"*/")
}

/// The part of phpdoc-parser's type tree the sniff reads.
enum Type {
    Identifier(String),
    This,
    Union(Vec<Type>),
    Intersection(Vec<Type>),
    /// int<min, max>
    IntRange(String, String),
    /// What the sniff never asserts.
    Other,
}

/// Parses "Type $variable description" of an "@var" tag.
fn parse_var_value(v: &[u8]) -> (Option<Type>, String) {
    let mut p = Parser { s: v, i: 0 };
    let Some(typ) = p.parse_type() else {
        return (None, String::new());
    };
    p.skip_spaces();
    let rest = &p.s[p.i..];
    let variable = if rest.starts_with(b"$this") && !is_ident_char(p.peek_at(5)) {
        b"$this".as_slice()
    } else {
        &rest[..match_variable(rest)]
    };
    (Some(typ), String::from_utf8_lossy(variable).into_owned())
}

/// Matches U+0080 to U+00FF, as \x80-\xff in a Go regexp does, and returns its length.
fn latin1_len(s: &[u8], i: usize) -> usize {
    match s.get(i..i + 2) {
        Some([0xc2 | 0xc3, 0x80..=0xbf]) => 2,
        _ => 0,
    }
}

/// [a-zA-Z_\x80-\xff] at i, its length.
fn name_start_len(s: &[u8], i: usize) -> usize {
    match s.get(i) {
        Some(c) if c.is_ascii_alphabetic() || *c == b'_' => 1,
        _ => latin1_len(s, i),
    }
}

/// [0-9a-zA-Z_\x80-\xff] at i, with "-" when dash, its length.
fn name_char_len(s: &[u8], i: usize, dash: bool) -> usize {
    match s.get(i) {
        Some(c) if c.is_ascii_digit() || dash && *c == b'-' => 1,
        _ => name_start_len(s, i),
    }
}

/// `^(?:\\?[a-zA-Z_\x80-\xff][0-9a-zA-Z_\x80-\xff-]*)+`, its length.
fn match_identifier(s: &[u8]) -> usize {
    let mut i = 0;
    loop {
        let slash = usize::from(s.get(i) == Some(&b'\\'));
        let n = name_start_len(s, i + slash);
        if n == 0 {
            return i;
        }
        i += slash + n;
        loop {
            let n = name_char_len(s, i, true);
            if n == 0 {
                break;
            }
            i += n;
        }
    }
}

/// `^\$[a-zA-Z_\x80-\xff][0-9a-zA-Z_\x80-\xff]*`, its length.
fn match_variable(s: &[u8]) -> usize {
    if s.first() != Some(&b'$') {
        return 0;
    }
    let n = name_start_len(s, 1);
    if n == 0 {
        return 0;
    }
    let mut i = 1 + n;
    loop {
        let n = name_char_len(s, i, false);
        if n == 0 {
            return i;
        }
        i += n;
    }
}

/// A PHP integer literal with an optional "-".
fn is_integer(text: &str) -> bool {
    let text = text.strip_prefix('-').unwrap_or(text).as_bytes();
    let (digits, accepts): (&[u8], fn(&u8) -> bool) = match text {
        [b'0', b'b' | b'B', rest @ ..] => (rest, |c| matches!(c, b'0' | b'1')),
        [b'0', b'o' | b'O', rest @ ..] => (rest, |c| matches!(c, b'0'..=b'7')),
        [b'0', b'x' | b'X', rest @ ..] => (rest, u8::is_ascii_hexdigit),
        _ => (text, u8::is_ascii_digit),
    };
    digits
        .split(|&c| c == b'_')
        .all(|group| !group.is_empty() && group.iter().all(accepts))
}

/// The integers of a Go regexp all start with an optional "-" and a digit.
fn starts_with_integer(s: &[u8]) -> bool {
    let s = s.strip_prefix(b"-").unwrap_or(s);
    s.first().is_some_and(u8::is_ascii_digit)
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

fn is_ident_char(c: u8) -> bool {
    c == b'_' || c == b'-' || c.is_ascii_alphanumeric() || c >= 0x80
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek_at(&self, n: usize) -> u8 {
        self.s.get(self.i + n).copied().unwrap_or(0)
    }

    fn at(&self, chars: &[u8]) -> bool {
        self.s.get(self.i).is_some_and(|c| chars.contains(c))
    }

    fn skip_spaces(&mut self) {
        while self.at(b" \t") {
            self.i += 1;
        }
    }

    /// An atomic type or a union or intersection of them, None on a syntax error.
    fn parse_type(&mut self) -> Option<Type> {
        self.skip_spaces();
        if self.at(b"?") {
            self.i += 1;
            self.parse_atomic()?;
            return Some(Type::Other);
        }
        let first = self.parse_atomic()?;
        let save = self.i;
        self.skip_spaces();
        if !self.at(b"|&") {
            self.i = save;
            return Some(first);
        }
        let op = self.s[self.i];
        let mut types = vec![first];
        loop {
            let save = self.i;
            self.skip_spaces();
            if !self.at(&[op]) {
                self.i = save;
                break;
            }
            self.i += 1;
            self.skip_spaces();
            types.push(self.parse_atomic()?);
        }
        let save = self.i;
        self.skip_spaces();
        if self.at(b"|&") {
            return None;
        }
        self.i = save;
        Some(if op == b'|' {
            Type::Union(types)
        } else {
            Type::Intersection(types)
        })
    }

    fn parse_atomic(&mut self) -> Option<Type> {
        let rest = &self.s[self.i..];
        let identifier = match_identifier(rest);
        let t = if rest.starts_with(b"$this") && !is_ident_char(self.peek_at(5)) {
            self.i += 5;
            Type::This
        } else if identifier > 0 {
            let name = String::from_utf8_lossy(&rest[..identifier]).into_owned();
            self.i += identifier;
            if self.at(b"<") {
                return self.parse_generic(&name);
            }
            Type::Identifier(name)
        } else if rest.first() == Some(&b'(') {
            // phpdoc-parser returns the type inside parentheses as is
            self.i += 1;
            let inner = self.parse_type();
            self.skip_spaces();
            let inner = inner.filter(|_| self.at(b")"))?;
            self.i += 1;
            if self.at(b"[") {
                return Some(self.skip_other());
            }
            return Some(inner);
        } else if rest.first().is_some_and(|c| b"[{'\"".contains(c)) || starts_with_integer(rest) {
            return Some(self.skip_other());
        } else {
            return None;
        };
        if self.at(b"[({:<") {
            return Some(self.skip_other());
        }
        Some(t)
    }

    /// int<min, max>; other generics are never asserted.
    fn parse_generic(&mut self, name: &str) -> Option<Type> {
        let start = self.i;
        let mut depth = 0;
        let mut end = None;
        for (j, &c) in self.s.iter().enumerate().skip(self.i) {
            match c {
                b'<' => depth += 1,
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(j);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = end?;
        self.i = end + 1;
        if self.at(b"[({:<") {
            return Some(self.skip_other());
        }
        if name != "int" {
            return Some(Type::Other);
        }
        let inside = String::from_utf8_lossy(&self.s[start + 1..end]).into_owned();
        let bounds: Vec<&str> = inside.split(',').map(str::trim).collect();
        let is_bound = |bound: &&str| matches!(*bound, "min" | "max") || is_integer(bound);
        if bounds.len() != 2 || !bounds.iter().all(is_bound) {
            return Some(Type::Other);
        }
        Some(Type::IntRange(bounds[0].to_string(), bounds[1].to_string()))
    }

    /// Consumes a type the sniff never asserts, up to the next space outside brackets.
    fn skip_other(&mut self) -> Type {
        let mut depth = 0;
        while let Some(&c) = self.s.get(self.i) {
            if b"([{<".contains(&c) {
                depth += 1;
            } else if b")]}>".contains(&c) {
                depth -= 1;
            } else if depth == 0 && (is_space(c) || c == b'|' || c == b'&') {
                break;
            }
            self.i += 1;
        }
        Type::Other
    }
}

impl RequireExplicitAssertion {
    fn is_valid(&self, t: &Type) -> bool {
        match t {
            Type::Union(types) | Type::Intersection(types) => {
                types.iter().all(|t| self.is_valid_atomic(t))
            }
            _ => self.is_valid_atomic(t),
        }
    }

    fn is_valid_atomic(&self, t: &Type) -> bool {
        match t {
            Type::This | Type::Identifier(_) => true,
            Type::IntRange(..) => self.integer_ranges,
            _ => false,
        }
    }

    fn create_assert(&self, variable: &str, t: &Type) -> Option<String> {
        let (types, operator) = match t {
            Type::Union(types) => (types, "||"),
            Type::Intersection(types) => (types, "&&"),
            _ => {
                let conditions = self.create_conditions(variable, t);
                if conditions.is_empty() {
                    return None;
                }
                return Some(format!(r"\assert({});", conditions.join(" || ")));
            }
        };
        let mut conditions = Vec::new();
        for t in types {
            let inner = self.create_conditions(variable, t);
            if inner.is_empty() {
                return None;
            }
            conditions.extend(inner);
        }
        let mut formatted: Vec<String> = Vec::new();
        for c in conditions {
            let c = if operator == "||" && c.contains("&&") {
                format!("({c})")
            } else {
                c
            };
            if !formatted.contains(&c) {
                formatted.push(c);
            }
        }
        Some(format!(
            r"\assert({});",
            formatted.join(&format!(" {operator} "))
        ))
    }

    fn create_conditions(&self, v: &str, t: &Type) -> Vec<String> {
        let name = match t {
            Type::This => return vec![format!("{v} instanceof $this")],
            Type::Identifier(name) => name.as_str(),
            Type::IntRange(min, max) => {
                let mut conditions = vec![format!(r"\is_int({v})")];
                if !matches!(min.as_str(), "min" | "max") {
                    conditions.push(format!("{v} >= {min}"));
                }
                if !matches!(max.as_str(), "min" | "max") {
                    conditions.push(format!("{v} <= {max}"));
                }
                return vec![conditions.join(" && ")];
            }
            _ => return Vec::new(),
        };
        if let Some(conditions) = simple_conditions(v, name) {
            return conditions;
        }
        if self.integer_ranges {
            match name {
                "positive-int" | "non-negative-int" => {
                    return vec![format!(r"\is_int({v}) && {v} > 0")];
                }
                "negative-int" | "non-positive-int" => {
                    return vec![format!(r"\is_int({v}) && {v} < 0")];
                }
                "literal-int" => return vec![format!(r"\is_int({v})")],
                _ => {}
            }
        }
        let lower = name.to_ascii_lowercase();
        let is_class_string = matches!(name, "class-string" | "trait-string" | "enum-string");
        if self.advanced_string_types && name.ends_with("-string") && !is_class_string {
            let mut conditions = vec![format!(r"\is_string({v})")];
            if name == "callable-string" {
                conditions.push(format!(r"\is_callable({v})"));
            } else if name == "numeric-string" {
                conditions.push(format!(r"\is_numeric({v})"));
            } else if lower.starts_with("non-empty-") {
                conditions.push(format!("{v} !== ''"));
            } else if lower.starts_with("non-falsy-") {
                conditions.push(format!("(bool) {v} === true"));
            }
            return vec![conditions.join(" && ")];
        }
        if UNOFFICIAL_TYPES.contains(&name) || lower.ends_with("-string") {
            return Vec::new();
        }
        vec![format!("{v} instanceof {name}")]
    }
}

const SIMPLE_TYPES: &[&str] = &[
    "int", "integer", "false", "float", "string", "bool", "boolean", "callable", "self", "array",
    "iterable", "void", "never",
];

const UNOFFICIAL_TYPES: &[&str] = &[
    "null",
    "mixed",
    "scalar",
    "numeric",
    "true",
    "object",
    "resource",
    "static",
    "$this",
    "array-key",
    "list",
    "non-empty-array",
    "non-empty-list",
    "empty",
    "positive-int",
    "non-positive-int",
    "negative-int",
    "non-negative-int",
    "literal-int",
    "int-mask",
    "min",
    "max",
    "callable-array",
    "callable-string",
];

/// The conditions of a type that no option changes, None for other types.
fn simple_conditions(v: &str, name: &str) -> Option<Vec<String>> {
    Some(match name {
        "self" => vec![format!("{v} instanceof self")],
        "static" => vec![format!("{v} instanceof static")],
        "true" | "false" | "null" => vec![format!("{v} === {name}")],
        "mixed" | "void" | "never" | "never-return" | "never-returns" | "no-return" => Vec::new(),
        "integer" => vec![format!(r"\is_int({v})")],
        "boolean" => vec![format!(r"\is_bool({v})")],
        _ if SIMPLE_TYPES.contains(&name) => vec![format!(r"\is_{name}({v})")],
        "resource" | "object" | "numeric" => vec![format!(r"\is_{name}({v})")],
        "scalar" => ["int", "float", "bool", "string"]
            .iter()
            .map(|t| format!(r"\is_{t}({v})"))
            .collect(),
        _ => return None,
    })
}
