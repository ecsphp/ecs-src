use std::collections::HashMap;

use regex::bytes::{Regex, RegexBuilder};

use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds, replaces or spaces out the configured "header" comment at the top of
/// the file. Without a header it changes nothing.
#[derive(Clone)]
pub struct HeaderComment {
    header: String,
    phpdoc: bool,
    after_open: bool,
    separate: Separate,
    /// A header that matches stays as it is.
    validator: Option<Regex>,
}

#[derive(Clone, Copy, PartialEq)]
enum Separate {
    Both,
    Top,
    Bottom,
    None,
}

impl Default for HeaderComment {
    fn default() -> Self {
        Self {
            header: String::new(),
            phpdoc: false,
            after_open: false,
            separate: Separate::Both,
            validator: None,
        }
    }
}

const AFTER_OPEN: &str = "after_open";
const AFTER_DECLARE_STRICT: &str = "after_declare_strict";

impl Fixer for HeaderComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/HeaderCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        -30
    }

    /// It does nothing without options, so it only runs with a config.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        let option = |key| options.get(key).and_then(Value::as_str);
        if let Some(header) = option("header") {
            configured.header = header.to_string();
        }
        if let Some(comment_type) = option("comment_type") {
            configured.phpdoc = comment_type == "PHPDoc";
        }
        if let Some(location) = option("location") {
            configured.after_open = location == AFTER_OPEN;
        }
        if let Some(separate) = option("separate") {
            configured.separate = match separate {
                "top" => Separate::Top,
                "bottom" => Separate::Bottom,
                "none" => Separate::None,
                _ => Separate::Both,
            };
        }
        if let Some(validator) = option("validator") {
            configured.validator = php_regex(validator);
            if configured.validator.is_none() {
                options.refuse("validator");
                return None;
            }
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.header.trim().is_empty() || self.header.contains("*/") {
            return false;
        }
        if !s.is_monolithic_php() {
            return false;
        }
        if s.tokens().iter().any(|t| t.is(Kind::OpenTag, b"<?=")) {
            return false;
        }
        let location = if self.after_open {
            AFTER_OPEN
        } else {
            AFTER_DECLARE_STRICT
        };
        let before = s.render();
        s.fold_tag_space();
        let mut header = self.header_as_comment();

        // one try per place, the configured one when both are the same
        let mut slots: HashMap<usize, usize> = HashMap::new();
        let mut ordered: Vec<&str> = Vec::new();
        for possible in [AFTER_OPEN, AFTER_DECLARE_STRICT] {
            let slot = insertion_index(s, possible);
            if let Some(&pos) = slots.get(&slot) {
                if possible == location {
                    ordered[pos] = possible;
                }
                continue;
            }
            slots.insert(slot, ordered.len());
            ordered.push(possible);
        }

        if self.validator.is_some() {
            for possible in &ordered {
                let start = insertion_index(s, possible) - 1;
                if let Some(current) = self.current_index(s, &header, start)
                    && self.is_valid(&s.at(current).value)
                {
                    header = String::from_utf8_lossy(&s.at(current).value).into_owned();
                }
            }
        }

        for possible in ordered {
            let new_index = insertion_index(s, possible);
            let Some(current) = self.current_index(s, &header, new_index - 1) else {
                if possible == location {
                    self.insert(s, &header, new_index);
                }
                continue;
            };
            let same_comment = s.at(current).value == header.as_bytes();
            let expected_location = possible == location;
            if !same_comment || !expected_location {
                if expected_location != same_comment {
                    remove_header(s, current);
                }
                if possible == location {
                    self.insert(s, &header, new_index);
                }
                continue;
            }
            self.fix_whitespace(s, current);
        }

        s.clear_empty_tokens();
        s.unfold_tag_space();
        s.render() != before
    }
}

impl HeaderComment {
    fn header_as_comment(&self) -> String {
        let mut out = String::from(if self.phpdoc { "/**" } else { "/*" });
        out.push('\n');
        for line in self.header.replace('\r', "").split('\n') {
            out.push_str(
                format!(" * {line}").trim_end_matches([' ', '\t', '\n', '\r', '\0', '\x0b']),
            );
            out.push('\n');
        }
        out.push_str(" */");
        out
    }

    /// An existing header comment right after start.
    fn current_index(&self, s: &Stream, header: &str, start: usize) -> Option<usize> {
        let index = (start + 1..s.len()).find(|&j| !is_whitespace(s.at(j)))?;
        let t = s.at(index);
        if t.value.is_empty() || !matches!(t.kind, Kind::Comment | Kind::DocComment) {
            return None;
        }
        let mut next = index + 1;
        if next >= s.len()
            || matches!(self.separate, Separate::Top | Separate::None)
            || t.kind != Kind::DocComment
        {
            return Some(index);
        }
        if is_whitespace(s.at(next)) {
            if !is_blank_line(&s.at(next).value) {
                return Some(index);
            }
            next += 1;
        }
        let classy = [&b"class"[..], b"interface", b"trait", b"enum"];
        if next >= s.len()
            || !classy.iter().any(|w| word_at(s, next, w)) && !word_at(s, next, b"function")
        {
            return Some(index);
        }
        let v = &s.at(index).value;
        (*v == header.as_bytes() || self.is_valid(v)).then_some(index)
    }

    /// The text of the comment matches the validator.
    fn is_valid(&self, comment: &[u8]) -> bool {
        let Some(validator) = &self.validator else {
            return false;
        };
        let lines: Vec<&[u8]> = comment.split(|&c| c == b'\n').collect();
        let inner = lines.get(1..lines.len() - 1).unwrap_or_default();
        let text = inner.iter().map(|line| match *line {
            b" *" => &b""[..],
            line => line.strip_prefix(b" * ").unwrap_or(line),
        });
        validator.is_match(&text.collect::<Vec<_>>().join(&b'\n'))
    }

    fn insert(&self, s: &mut Stream, header: &str, index: usize) {
        let kind = if self.phpdoc {
            Kind::DocComment
        } else {
            Kind::Comment
        };
        s.insert_at(index, Token::new(kind, header.as_bytes().to_vec()));
        self.fix_whitespace(s, index);
    }

    fn fix_whitespace(&self, s: &mut Stream, header: usize) {
        let expected_after = if matches!(self.separate, Separate::Both | Separate::Bottom)
            && next_meaningful(s, header).is_some()
        {
            2
        } else {
            1
        };
        if header == s.len() - 1 {
            s.insert_at(
                header + 1,
                Token::new(Kind::Whitespace, b"\n".repeat(expected_after)),
            );
        } else {
            let count = line_break_count(s, header, true);
            let next_is_space = header + 1 < s.len() && is_whitespace(s.at(header + 1));
            if count < expected_after {
                let missing = b"\n".repeat(expected_after - count);
                if next_is_space {
                    let value = [missing, s.at(header + 1).value.to_vec()].concat();
                    s.set_value(header + 1, value);
                } else {
                    s.insert_at(header + 1, Token::new(Kind::Whitespace, missing));
                }
            } else if count > expected_after && next_is_space {
                let value = strip_leading_newlines(&s.at(header + 1).value, count - expected_after);
                s.set_value(header + 1, value);
            }
        }

        let expected_before = if matches!(self.separate, Separate::Both | Separate::Top) {
            2
        } else {
            1
        };
        if let Some(tag) = s.prev_non_whitespace(header).filter(|&i| {
            s.kind(i) == Kind::OpenTag && matches!(s.at(i).value.last(), Some(b' ' | b'\t'))
        }) {
            let v = &s.at(tag).value;
            let v = [&v[..v.len() - 1], b"\n"].concat();
            s.set_value(tag, v);
        }
        let count = line_break_count(s, header, false);
        if count < expected_before {
            s.insert_at(
                header,
                Token::new(Kind::Whitespace, b"\n".repeat(expected_before - count)),
            );
        }
    }
}

/// Where the header goes: after the open tag, or after declare(strict_types=1);
/// when that follows it.
fn insertion_index(s: &Stream, location: &str) -> usize {
    let open = usize::from(!s.is_empty() && s.kind(0) == Kind::InlineHtml);
    if location == AFTER_OPEN {
        return open + 1;
    }
    let mut at = Some(open);
    for step in 0..7 {
        at = at.and_then(|i| next_meaningful(s, i));
        let Some(i) = at else {
            return open + 1;
        };
        let expected = match step {
            0 => word_at(s, i, b"declare"),
            1 => punct_at(s, i, b"("),
            2 => word_at(s, i, b"strict_types"),
            3 => punct_at(s, i, b"="),
            4 => s.kind(i) == Kind::Number,
            5 => punct_at(s, i, b")"),
            _ => punct_at(s, i, b";"),
        };
        if !expected {
            return open + 1;
        }
    }
    at.map_or(open + 1, |i| i + 1)
}

fn remove_header(s: &mut Stream, index: usize) {
    let mut newline_removed = false;
    if index > 0 && is_whitespace(s.at(index - 1)) {
        let content = s.at(index - 1).value.to_vec();
        if content.iter().any(|&c| c == b'\r' || c == b'\n') {
            newline_removed = true;
        }
        s.set_value(index - 1, strip_trailing_line(&content));
    }
    if !newline_removed && index + 1 < s.len() && is_whitespace(s.at(index + 1)) {
        let value = strip_leading_newlines(&s.at(index + 1).value, 1);
        s.set_value(index + 1, value);
    }
    clear_and_merge(s, index);
}

/// Tokens::clearTokenAndMergeSurroundingWhitespace.
fn clear_and_merge(s: &mut Stream, index: usize) {
    let count = s.len();
    s.set_value(index, b"".to_vec());
    if index == count - 1 {
        return;
    }
    let Some(next) = (index + 1..s.len()).find(|&j| !s.at(j).value.is_empty()) else {
        return;
    };
    if !is_whitespace(s.at(next)) {
        return;
    }
    let prev = (0..index).rev().find(|&j| !s.at(j).value.is_empty());
    match prev {
        Some(p) if is_whitespace(s.at(p)) => {
            let value = [s.at(p).value.to_vec(), s.at(next).value.to_vec()].concat();
            s.set_value(p, value);
        }
        _ => {
            let at = prev.map_or(0, |p| p + 1);
            if at < s.len() && s.at(at).value.is_empty() {
                let value = s.at(next).value.to_vec();
                s.set(at, Token::new(Kind::Whitespace, value));
            }
        }
    }
    s.set_value(next, b"".to_vec());
}

/// The line breaks in the whitespace next to index, and in the open tag
/// before it.
fn line_break_count(s: &Stream, index: usize, forward: bool) -> usize {
    let mut count = 0;
    let mut i = index;
    loop {
        if forward {
            i += 1;
            if i >= s.len() {
                break;
            }
        } else {
            if i == 0 {
                break;
            }
            i -= 1;
        }
        let t = s.at(i);
        let newlines = t.value.iter().filter(|&&c| c == b'\n').count();
        if is_whitespace(t) {
            count += newlines;
            continue;
        }
        if !forward && t.kind == Kind::OpenTag {
            count += newlines;
        }
        if !t.value.is_empty() {
            break;
        }
    }
    count
}

/// Drops "(?:\r\n|\n|\r)?[ \t]*$".
fn strip_trailing_line(v: &[u8]) -> Vec<u8> {
    let end = v.len()
        - v.iter()
            .rev()
            .take_while(|&&c| c == b' ' || c == b'\t')
            .count();
    let v = &v[..end];
    let v = v
        .strip_suffix(b"\r\n")
        .or_else(|| v.strip_suffix(b"\n"))
        .or_else(|| v.strip_suffix(b"\r"))
        .unwrap_or(v);
    v.to_vec()
}

/// Drops up to n leading line breaks, like /^\R{n}/.
fn strip_leading_newlines(v: &[u8], n: usize) -> Vec<u8> {
    let mut v = v;
    for _ in 0..n {
        let stripped = v
            .strip_prefix(b"\r\n")
            .or_else(|| v.strip_prefix(b"\n"))
            .or_else(|| v.strip_prefix(b"\r"));
        match stripped {
            Some(rest) => v = rest,
            None => break,
        }
    }
    v.to_vec()
}

/// "^[ \t]*(?:\r\n|\n|\r)[ \t]*$"
fn is_blank_line(v: &[u8]) -> bool {
    let is_space = |c: &u8| *c == b' ' || *c == b'\t';
    let start = v.iter().take_while(|c| is_space(c)).count();
    let rest = &v[start..];
    let rest = rest
        .strip_prefix(b"\r\n")
        .or_else(|| rest.strip_prefix(b"\n"))
        .or_else(|| rest.strip_prefix(b"\r"));
    rest.is_some_and(|r| r.iter().all(is_space))
}

fn is_whitespace(t: &Token) -> bool {
    !t.value.is_empty() && t.kind == Kind::Whitespace
}

fn word_at(s: &Stream, i: usize, word: &[u8]) -> bool {
    let t = s.at(i);
    !t.value.is_empty()
        && matches!(t.kind, Kind::Keyword | Kind::Ident)
        && t.value.eq_ignore_ascii_case(word)
}

fn punct_at(s: &Stream, i: usize, v: &[u8]) -> bool {
    s.at(i).is(Kind::Punct, v)
}

/// The next non-empty token that is no whitespace or comment.
fn next_meaningful(s: &Stream, index: usize) -> Option<usize> {
    (index + 1..s.len()).find(|&j| !s.at(j).value.is_empty() && !s.at(j).is_trivia())
}

/// A pattern with its delimiters, like "/foo/i". None when only PCRE knows a
/// part of it, e.g. a lookahead.
fn php_regex(pattern: &str) -> Option<Regex> {
    let pattern = pattern.trim_start();
    let open = pattern.chars().next()?;
    let close = match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        _ => open,
    };
    let end = pattern.rfind(close).filter(|&end| end > 0)?;
    let mut builder = RegexBuilder::new(&pattern[open.len_utf8()..end]);
    // without "u", PCRE matches bytes
    builder.unicode(false);
    for flag in pattern[end + close.len_utf8()..].trim_end().chars() {
        match flag {
            'i' => builder.case_insensitive(true),
            'm' => builder.multi_line(true),
            's' => builder.dot_matches_new_line(true),
            'x' => builder.ignore_whitespace(true),
            'u' => builder.unicode(true),
            _ => return None,
        };
    }
    builder.build().ok()
}
