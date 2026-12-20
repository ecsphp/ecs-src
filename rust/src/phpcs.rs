//! How PHP_CodeSniffer sees the stream: its "//" and "#" comments end with
//! their line break, and tabs count up to the next multiple of 4 columns.

use crate::function_body::after_last_break;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

pub const TAB_WIDTH: usize = 4;

impl Stream {
    /// How many bytes of the whitespace at i belong to the line comment before it.
    pub fn comment_newline(&self, i: usize) -> usize {
        if i == 0 || !self.at(i - 1).is_line_comment() {
            return 0;
        }
        let v = &self.at(i).value;
        if v.starts_with(b"\r\n") {
            2
        } else {
            usize::from(v.starts_with(b"\n") || v.starts_with(b"\r"))
        }
    }

    /// The whitespace at i is more than the line break of a line comment.
    pub fn is_phpcs_space(&self, i: usize) -> bool {
        i < self.len()
            && self.kind(i) == Kind::Whitespace
            && self.comment_newline(i) < self.at(i).value.len()
    }

    /// Removes the whitespace at i but for the line break of a line comment.
    /// Returns whether the token is gone.
    pub fn drop_phpcs_space(&mut self, i: usize) -> bool {
        let keep = self.comment_newline(i);
        if keep == 0 {
            self.remove_at(i);
            return true;
        }
        let kept = self.at(i).value[..keep].to_vec();
        self.set_value(i, kept);
        false
    }

    /// Columns that the token at i takes.
    pub fn phpcs_width(&self, i: usize) -> usize {
        let mut start = i;
        let mut line = &b""[..];
        while start > 0 {
            start -= 1;
            let v = &self.at(start).value;
            if let Some(newline) = v.iter().rposition(|&c| c == b'\n') {
                line = &v[newline + 1..];
                start += 1;
                break;
            }
        }
        let before = (start..i).fold(expand_tabs(line, 0).1, |column, j| {
            expand_tabs(&self.at(j).value, column).1
        });
        expand_tabs(&self.at(i).value, before).1 - before
    }

    /// The ")" at i closes the parentheses of a control structure with a body.
    pub fn closes_scope_condition(&self, i: usize) -> bool {
        let owner = self
            .match_backward(i)
            .and_then(|open| self.prev_non_whitespace(open));
        self.is_any_keyword(
            owner,
            &[
                b"if", b"elseif", b"for", b"foreach", b"while", b"switch", b"declare", b"catch",
            ],
        )
    }
}

/// The line break the file uses: its first one, "\n" without any.
pub fn line_end(s: &Stream) -> &'static [u8] {
    for (i, t) in s.tokens().iter().enumerate() {
        let Some(at) = t.value.iter().position(|c| matches!(c, b'\r' | b'\n')) else {
            continue;
        };
        if t.value[at] == b'\n' {
            return b"\n";
        }
        let next = t.value.get(at + 1).or_else(|| {
            s.tokens()
                .get(i + 1)
                .filter(|_| at + 1 == t.value.len())
                .and_then(|n| n.value.first())
        });
        return if next == Some(&b'\n') { b"\r\n" } else { b"\r" };
    }
    b"\n"
}

pub fn has_open_tag(s: &Stream, with_echo: bool) -> bool {
    s.tokens()
        .iter()
        .any(|t| t.kind == Kind::OpenTag && (with_echo || t.value != b"<?="))
}

/// The last token that is not empty.
pub fn last_token(s: &Stream) -> Option<usize> {
    s.tokens().iter().rposition(|t| !t.value.is_empty())
}

/// Adds a line break after the last token.
pub fn end_line(s: &mut Stream, last: usize, line_break: &[u8]) {
    if matches!(s.kind(last), Kind::Whitespace | Kind::InlineHtml) {
        s.set_value(last, [&s.at(last).value, line_break].concat());
    } else {
        s.insert_at(last + 1, Token::new(Kind::Whitespace, line_break));
    }
}

/// Whitespace as PHP's trim() sees it, without line breaks.
pub fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\0' | b'\x0b')
}

/// v without the line break that PHP lexes as part of the "?>" before it.
pub fn after_close_tag(v: &[u8]) -> &[u8] {
    v.strip_prefix(b"\r\n")
        .or_else(|| v.strip_prefix(b"\n"))
        .unwrap_or(v)
}

/// The word at i names something case-sensitive: "const PUBLIC = 1",
/// "case Exit;", "f(Exit: 1)" or the array key in "a $b[Exit]".
pub fn is_exact_name(s: &Stream, i: usize) -> bool {
    if is_string_key(s, i) {
        return true;
    }
    let next = s.next_meaningful(i);
    s.is_punct(next, b"=")
        || next.is_some_and(|n| s.is_named_argument_colon(n))
        || (s.is_punct(next, b";") && s.is_keyword(s.prev_meaningful(i), b"case"))
}

/// The word at i is the unquoted key in a string like "a $b[key]", not the
/// constant in "a {$b[KEY]}".
fn is_string_key(s: &Stream, i: usize) -> bool {
    if i < 3
        || s.kind(i - 2) != Kind::Variable
        || !s.is_punct(Some(i - 1), b"[")
        || !s.is_punct(Some(i + 1), b"]")
    {
        return false;
    }
    // no offset in code has a variable or a part of a string right behind it
    let Some(next) = s.tokens().get(i + 2) else {
        return false;
    };
    if next.kind != Kind::String || next.part == Part::Whole {
        return next.kind == Kind::Variable;
    }
    let before = s.at(i - 3);
    match before.kind {
        _ if !next.value.starts_with(b"}") => true,
        Kind::String => !before.value.ends_with(b"{") || before.value.ends_with(b"\\{"),
        Kind::Variable | Kind::Ident => true,
        _ => before.value == b"]",
    }
}

/// Lowercases each keyword that is one of words.
pub fn lowercase_keywords(s: &mut Stream, words: &[&[u8]]) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let t = s.at(i);
        if t.kind != Kind::Keyword || !t.value.iter().any(u8::is_ascii_uppercase) {
            continue;
        }
        let lower = t.value.to_ascii_lowercase();
        if !words.contains(&lower.as_slice()) || is_exact_name(s, i) {
            continue;
        }
        // "use function" and "use const" are imports
        if matches!(lower.as_slice(), b"function" | b"const")
            && s.is_keyword(s.prev_non_whitespace(i), b"use")
        {
            continue;
        }
        s.set_value(i, lower);
        changed = true;
    }
    changed
}

/// Characters of v; each byte that is not UTF-8 counts as one.
pub fn char_count(v: &[u8]) -> usize {
    v.utf8_chunks()
        .map(|c| c.valid().chars().count() + c.invalid().len())
        .sum()
}

/// What Slevomat writes has tabs for the spaces at the start of a line.
pub fn spaces_to_tabs(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for line in v.split_inclusive(|&c| c == b'\n') {
        let spaces = line.iter().take_while(|&&c| c == b' ').count();
        out.resize(out.len() + spaces / TAB_WIDTH, b'\t');
        out.extend_from_slice(&line[spaces - spaces % TAB_WIDTH..]);
    }
    out
}

/// v with each tab replaced by spaces up to the next multiple of 4 columns,
/// and the column after it. Columns start at 0.
pub fn expand_tabs(v: &[u8], mut col: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(v.len());
    for (n, part) in v.split(|&c| c == b'\t').enumerate() {
        if n > 0 {
            let width = TAB_WIDTH - col % TAB_WIDTH;
            out.resize(out.len() + width, b' ');
            col += width;
        }
        out.extend_from_slice(part);
        col += char_count(part);
    }
    (out, col)
}

/// The columns that the token at i takes up.
pub fn width(s: &Stream, i: usize) -> usize {
    let mut line_start = i;
    let mut line = Vec::new();
    while line_start > 0 {
        line_start -= 1;
        let v = &s.at(line_start).value;
        if let Some(at) = v.iter().rposition(|&c| c == b'\n') {
            line.extend_from_slice(&v[at + 1..]);
            line_start += 1;
            break;
        }
    }
    for t in &s.tokens()[line_start..i] {
        line.extend_from_slice(&t.value);
    }
    let col = expand_tabs(&line, 0).1;
    expand_tabs(&s.at(i).value, col).1 - col
}

/// The column of the token at i, from 0.
pub fn column(s: &Stream, i: usize) -> usize {
    let mut line: Vec<&[u8]> = Vec::new();
    for t in s.tokens()[..i].iter().rev() {
        line.push(after_last_break(&t.value));
        if t.has_newline() {
            break;
        }
    }
    line.reverse();
    expand_tabs(&line.concat(), 0).1
}

/// The ")" of the cast that opens at i. PHP lexes "(int)" as one wherever it is.
pub fn cast_close(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_punct(Some(i), b"(") {
        return None;
    }
    let skip_padding = |j: usize| {
        j + usize::from(s.tokens().get(j).is_some_and(|t| {
            t.kind == Kind::Whitespace && t.value.iter().all(|c| matches!(c, b' ' | b'\t'))
        }))
    };
    let name = skip_padding(i + 1);
    let t = s.tokens().get(name)?;
    let is_void = t.kind == Kind::Ident && t.value.eq_ignore_ascii_case(b"void");
    if !is_void && !t.names_cast_type() {
        return None;
    }
    Some(skip_padding(name + 1)).filter(|&close| s.is_punct(Some(close), b")"))
}

/// The comment is a "phpcs:ignore" or the like, which PHP_CodeSniffer does not
/// see as a comment.
pub fn is_annotation(comment: &[u8]) -> bool {
    let skip = |c: &u8| matches!(c, b' ' | b'\t' | b'/' | b'*' | b'#');
    let start = comment.iter().position(|c| !skip(c));
    let text = &comment[start.unwrap_or(comment.len())..];
    let text = text.strip_prefix(b"@").unwrap_or(text);
    [
        &b"phpcs:set"[..],
        b"phpcs:disable",
        b"phpcs:enable",
        b"phpcs:ignore",
    ]
    .iter()
    .any(|name| {
        text.get(..name.len())
            .is_some_and(|v| v.eq_ignore_ascii_case(name))
    })
}

/// PHP_CodeSniffer takes "/**text */" for a doc comment too.
pub fn is_doc_block(t: &Token) -> bool {
    t.kind == Kind::DocComment
        || (t.kind == Kind::Comment && t.value.starts_with(b"/**") && t.value != b"/**/")
}
