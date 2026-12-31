use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_report::{Report, ReportOnly, is_arithmetic, is_comparison};
use crate::phpcs_scope::is_inline_then;
use crate::sniff_options::int;
use crate::token::Kind;

/// Reports comments with too much code.
pub struct CommentedOutCodeSniff {
    pub max_percentage: i64,
}

impl Default for CommentedOutCodeSniff {
    fn default() -> Self {
        Self { max_percentage: 35 }
    }
}

impl ReportOnly for CommentedOutCodeSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\CommentedOutCodeSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            max_percentage: int(options, "maxPercentage", self.max_percentage),
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let mut i = 0;
        while i < f.len() {
            if !f.is_plain_comment(i) || f.content(i).starts_with(b"//end ") {
                i += 1;
                continue;
            }
            let (comment, next) = comment_block(f, i);
            let percent = code_percent(&comment);
            if percent as i64 > self.max_percentage {
                let message =
                    format!("This comment is {percent}% valid code; is this commented out code?");
                report.add(i, "Found", message);
            }
            i = next;
        }
    }
}

/// The text of the comment and of those on the next lines, and what follows.
fn comment_block(f: &PhpcsFile, start: usize) -> (Vec<u8>, usize) {
    let is_block = f.content(start).starts_with(b"/*");
    let mut comment = Vec::new();
    let mut last_line = f.line(start);
    let mut next = start + 1;
    for i in start..f.len() {
        if !f.is_empty(i) {
            break;
        }
        if f.is_space(i) {
            continue;
        }
        let line = f.line(i);
        if f.kind(i) == Kind::Comment && f.is_annotation(i) {
            last_line = line;
            continue;
        }
        let starts_block = last_line < line && f.content(i).starts_with(b"/*");
        if !is_block && (starts_block || last_line + 1 < line) {
            break;
        }
        let mut text = trim(f.content(i));
        let mut is_end = false;
        let mut strip = |start: &[u8]| text = text.strip_prefix(start).unwrap_or(text);
        if is_block {
            strip(b"/**");
            strip(b"/*");
            if let Some(rest) = text.strip_suffix(b"*/") {
                text = rest;
                is_end = true;
            }
            text = text.strip_prefix(b"*").unwrap_or(text);
        } else {
            strip(b"//");
            strip(b"#");
        }
        comment.extend_from_slice(text);
        comment.extend_from_slice(f.eol);
        last_line = line;
        next = i + 1;
        if is_end {
            break;
        }
    }
    (comment, next)
}

/// "@SuppressWarnings(foo)"
fn is_annotation(comment: &[u8]) -> bool {
    let is_part = |c: &u8| c.is_ascii_alphabetic() || b"()._-".contains(c);
    let name = trim(comment).strip_prefix(b"@");
    name.is_some_and(|name| !name.is_empty() && name.iter().all(is_part))
}

/// Without digits, and with one "-" for each line of "-", "=", "#" or "*".
fn cleaned(comment: &[u8]) -> Vec<u8> {
    let is_frame = |c: &u8| b"-=#*".contains(c);
    let mut text = Vec::new();
    for run in comment.chunk_by(|a, b| is_frame(a) && is_frame(b)) {
        text.extend_from_slice(if run.len() > 1 { b"-" } else { run });
    }
    text.retain(|c| !c.is_ascii_digit());
    trim(&text).to_vec()
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Space,
    Comment,
    /// A name, ".", comparison or arithmetic, as in plain text.
    Text,
    Code,
}

fn code_percent(comment: &[u8]) -> usize {
    let text = if is_annotation(comment) {
        Vec::new()
    } else {
        cleaned(comment)
    };
    if text.is_empty() {
        return 0;
    }
    let f = PhpcsFile::new([b"<?php ", text.as_slice(), b" ?>"].concat());
    let last = f.len() - 1;
    if last < 2 || !f.is_space(1) || f.kind(last) != Kind::CloseTag {
        return 0;
    }
    let mut parts = parts(&f);
    parts.drain(..2);
    parts.pop();
    match parts.last() {
        Some(Part::Space) => _ = parts.pop(),
        Some(Part::Comment) => {}
        _ => return 0,
    }
    if parts.iter().filter(|&&part| part != Part::Space).count() < 3 {
        return 0;
    }
    let code = parts.iter().filter(|&&part| part == Part::Code).count();
    // as a float: the error in it can round up one percent more
    (code as f64 / parts.len() as f64 * 100.0).ceil() as usize
}

fn parts(f: &PhpcsFile) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut places = Vec::new();
    let mut last = Last::default();
    for i in 0..f.len() {
        let mut word = f.orig(i).to_ascii_lowercase();
        let part = match f.kind(i) {
            Kind::Whitespace => Part::Space,
            Kind::Comment => Part::Comment,
            Kind::Punct if f.is_any(i, &[b".", b"??"]) => Part::Text,
            Kind::Punct if is_comparison(f, i) || is_arithmetic(f, i) => Part::Text,
            Kind::AttributeStart => {
                word = b"#[".to_vec();
                Part::Code
            }
            Kind::Ident if is_word(f, i, &word, &last) || is_label(f, i, &words) => Part::Text,
            Kind::Keyword if is_keyword_word(f, i, &word, &last) => Part::Text,
            _ => Part::Code,
        };
        places.push(parts.len());
        if f.kind(i) == Kind::String && word.starts_with(b"`") {
            add_shell_parts(&mut parts, f, i);
        } else {
            parts.push(part);
        }
        if part == Part::Text && matches!(f.kind(i), Kind::Ident | Kind::Keyword) {
            word = b"string".to_vec();
        } else if f.is_argument_name(i) {
            word = b"param_name".to_vec();
        }
        words.push(word.clone());
        if !matches!(part, Part::Space | Part::Comment) {
            last = Last { at: Some(i), word };
        }
    }
    // true, false and null before a token that a name follows are names as well
    for i in 0..f.len() {
        let is_constant = matches!(words[i].as_slice(), b"true" | b"false" | b"null");
        let next = f.next_effective(i + 1).map(|next| Last {
            at: Some(next),
            word: words[next].clone(),
        });
        if is_constant && f.kind(i) == Kind::Ident && next.is_some_and(|next| next.is_before_name())
        {
            parts[places[i]] = Part::Text;
        }
    }
    parts
}

/// The name at i is a goto label: "parent:", with no "::", "case", "enum" or
/// "?" of a ternary between it and the start of the statement.
fn is_label(f: &PhpcsFile, i: usize, words: &[Vec<u8>]) -> bool {
    const LABELS: &[&[u8]] = &[
        b"true", b"false", b"null", b"self", b"parent", b"exit", b"die",
    ];
    let is_name = LABELS
        .iter()
        .any(|word| f.orig(i).eq_ignore_ascii_case(word));
    if !is_name
        || !f.is(f.next_effective(i + 1), b":")
        || f.is_argument_name(i)
        || i > 0 && f.is(i - 1, b"::")
    {
        return false;
    }
    for x in (1..i).rev() {
        match words[x].as_slice() {
            b"::" | b"case" | b"enum" => return false,
            b"?" if is_inline_then(f, x) => return false,
            b";" | b"{" => return true,
            _ if f.kind(x) == Kind::OpenTag => return true,
            _ => {}
        }
    }
    true
}

/// The last token that is neither whitespace nor a comment.
#[derive(Default)]
struct Last {
    at: Option<usize>,
    /// In lower case, "string" for a name.
    word: Vec<u8>,
}

impl Last {
    /// PHP takes a keyword behind it for a name.
    fn is_before_name(&self) -> bool {
        matches!(
            self.word.as_slice(),
            b"->"
                | b"?->"
                | b"function"
                | b"class"
                | b"interface"
                | b"trait"
                | b"enum"
                | b"extends"
                | b"implements"
                | b"#["
                | b"new"
                | b"const"
                | b"\\"
                | b"use"
                | b"namespace"
                | b"::"
                | b"goto"
        )
    }
}

fn is_word(f: &PhpcsFile, i: usize, word: &[u8], last: &Last) -> bool {
    let is_after = last.is_before_name();
    let next = f.next_effective(i + 1);
    match word {
        _ if word.contains(&b'\\') => false,
        b"eval" => is_after && !f.is_argument_name(i),
        b"exit" | b"die" => is_after && !f.is_argument_name(i),
        b"true" | b"false" | b"null" | b"self" | b"parent" => {
            let is_class = matches!(word, b"self" | b"parent");
            let is_function =
                |amp: usize| f.is(amp, b"&") && f.is_keyword(f.prev_effective(amp), b"function");
            let is_name = match last.word.as_slice() {
                b"const" => f.is(next, b"="),
                b"new" => !is_class,
                _ if is_after => true,
                b"&" => last.at.is_some_and(is_function),
                _ => f.is(next, b"("),
            };
            is_name && !f.is_argument_name(i)
        }
        b"__class__" | b"__dir__" | b"__file__" | b"__function__" | b"__line__" | b"__method__"
        | b"__namespace__" | b"__trait__" | b"__property__" | b"__halt_compiler" => false,
        _ => !f.is_argument_name(i),
    }
}

fn is_keyword_word(f: &PhpcsFile, i: usize, word: &[u8], last: &Last) -> bool {
    if f.is_argument_name(i) {
        return false;
    }
    let next = f.next_effective(i + 1);
    let last_word = last.word.as_slice();
    let is_kept = match last_word {
        b"new" => matches!(word, b"class" | b"static"),
        b"class" => matches!(word, b"extends" | b"implements"),
        b"const" => !f.is_any(next, &[b"=", b";"]),
        _ => false,
    } || word == b"namespace"
        && next.is_some_and(|next| f.kind(next) == Kind::Ident && f.orig(next).starts_with(b"\\"));
    if last.is_before_name() && !is_kept {
        return true;
    }
    match word {
        b"array" => next.is_some() && !f.is(next, b"("),
        b"function" | b"const" => last_word == b"use",
        b"readonly" => f.is(next, b"("),
        b"fn" | b"match" => !f.is(next, b"("),
        b"enum" => !next.is_some_and(|next| f.kind(next) == Kind::Ident && next == i + 2),
        _ => false,
    }
}

/// "`", each line and variable, and "`".
fn add_shell_parts(parts: &mut Vec<Part>, f: &PhpcsFile, i: usize) {
    let command = f.orig(i);
    let is_closed = command.len() > 1 && command.ends_with(b"`");
    let mut rest = &command[1..command.len() - usize::from(is_closed)];
    parts.push(Part::Code);
    loop {
        let is_start = |c: u8| c.is_ascii_alphabetic() || c == b'_' || c >= 0x80;
        let variable = rest.windows(2).position(|v| v[0] == b'$' && is_start(v[1]));
        let text = &rest[..variable.unwrap_or(rest.len())];
        let lines = text.split_inclusive(|&c| c == b'\n').count();
        parts.extend(vec![Part::Text; lines]);
        let Some(at) = variable else {
            break;
        };
        parts.push(Part::Code);
        let is_part = |c: &&u8| is_start(**c) || c.is_ascii_digit();
        let len = rest[at + 1..].iter().take_while(is_part).count();
        rest = &rest[at + 1 + len..];
    }
    if is_closed {
        parts.push(Part::Code);
    }
}
