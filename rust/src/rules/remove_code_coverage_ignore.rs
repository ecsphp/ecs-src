use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

const TAG: &[u8] = b"@codeCoverageIgnore";

/// Removes @codeCoverageIgnore, @codeCoverageIgnoreStart and
/// @codeCoverageIgnoreEnd comments and docblock lines.
pub struct RemoveCodeCoverageIgnore;

impl Fixer for RemoveCodeCoverageIgnore {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveCodeCoverageIgnoreFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveCodeCoverageIgnoreFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::Comment) || s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let t = s.at(i);
            if !contains(&t.value, TAG) {
                continue;
            }
            match t.kind {
                Kind::Comment => {
                    if is_ignore_comment(&t.value) {
                        remove_with_its_line(s, i);
                        changed = true;
                    }
                }
                Kind::DocComment => {
                    let doc = remove_tag_lines(&t.value);
                    if is_empty_doc(&doc) {
                        remove_with_its_line(s, i);
                        changed = true;
                        continue;
                    }
                    let doc = remove_empty_last_line(doc);
                    if doc != t.value.as_slice() {
                        s.set_value(i, doc);
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        changed
    }
}

fn contains(v: &[u8], needle: &[u8]) -> bool {
    v.windows(needle.len()).any(|w| w == needle)
}

/// What "\s" matches in PCRE without the u flag.
fn is_pcre_space(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r' | b' ')
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The tag at the start of v, as "@codeCoverageIgnore(Start|End)?\b" matches it.
fn starts_with_tag(v: &[u8]) -> bool {
    let Some(rest) = v.strip_prefix(TAG) else {
        return false;
    };
    let ends_word = |r: &[u8]| r.first().is_none_or(|&c| !is_word(c));
    ends_word(rest)
        || [&b"Start"[..], b"End"]
            .iter()
            .any(|suffix| rest.strip_prefix(*suffix).is_some_and(ends_word))
}

/// "#^(//|\#|/\*)\s*@codeCoverageIgnore(Start|End)?\b.*$#s"
fn is_ignore_comment(v: &[u8]) -> bool {
    let rest = if v.starts_with(b"//") || v.starts_with(b"/*") {
        &v[2..]
    } else if v.starts_with(b"#") {
        &v[1..]
    } else {
        return false;
    };
    let space = rest.iter().take_while(|&&c| is_pcre_space(c)).count();
    starts_with_tag(&rest[space..])
}

/// Drops every "[ \t]*\*[ \t]*@codeCoverageIgnore(Start|End)?\b[^\n]*\n" line.
fn remove_tag_lines(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for line in v.split_inclusive(|&c| c == b'\n') {
        if !(line.ends_with(b"\n") && is_tag_line(line)) {
            out.extend_from_slice(line);
        }
    }
    out
}

fn is_tag_line(line: &[u8]) -> bool {
    let skip = |v: &[u8]| v.iter().take_while(|&&c| c == b' ' || c == b'\t').count();
    let rest = &line[skip(line)..];
    let Some(rest) = rest.strip_prefix(b"*") else {
        return false;
    };
    starts_with_tag(&rest[skip(rest)..])
}

/// "#^/\*\*[\s*]*\*/$#"
fn is_empty_doc(v: &[u8]) -> bool {
    v.len() >= 5
        && v.starts_with(b"/**")
        && v.ends_with(b"*/")
        && v[3..v.len() - 2]
            .iter()
            .all(|&c| c == b'*' || is_pcre_space(c))
}

/// Drops "\n[ \t]*\*[ \t]*" right before the "\n[ \t]*\*/" the doc ends with.
fn remove_empty_last_line(mut v: Vec<u8>) -> Vec<u8> {
    let is_blank = |c: &u8| *c == b' ' || *c == b'\t';
    let Some(before_close) = v.strip_suffix(b"*/") else {
        return v;
    };
    let indent = before_close
        .iter()
        .rev()
        .take_while(|c| is_blank(c))
        .count();
    let last_newline = before_close.len() - indent;
    if last_newline == 0 || v[last_newline - 1] != b'\n' {
        return v;
    }
    let end = last_newline - 1;
    let Some(start) = v[..end].iter().rposition(|&c| c == b'\n') else {
        return v;
    };
    let line = &v[start + 1..end];
    let star = line.iter().take_while(|c| is_blank(c)).count();
    if line.get(star) == Some(&b'*') && line[star + 1..].iter().all(is_blank) {
        v.drain(start..end);
    }
    v
}

/// Token::isWhitespace() of PHP-CS-Fixer, which an empty token passes too.
fn is_whitespace(v: &[u8]) -> bool {
    v.iter()
        .all(|&c| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0b'))
}

fn remove_with_its_line(s: &mut Stream, i: usize) {
    // PHP-CS-Fixer moves the trailing space of a comment to the next whitespace token
    let trailing = trailing_space(&s.at(i).value).to_vec();
    s.set_value(i, Vec::new());
    if !trailing.is_empty() {
        if i + 1 < s.len() && is_whitespace(&s.at(i + 1).value) {
            let v = [&trailing[..], s.at(i + 1).value.as_slice()].concat();
            s.set_value(i + 1, v);
        } else {
            s.insert_at(i + 1, Token::new(Kind::Whitespace, trailing));
        }
    }
    let Some(prev) = i.checked_sub(1) else {
        return;
    };
    // PHP's open tag holds the first space after it, the rest is the whitespace token
    let head_len = open_tag_space_len(s, prev);
    let value = s.at(prev).value.as_slice();
    if value.len() == head_len && head_len > 0 {
        return;
    }
    let (head, rest) = value.split_at(head_len);
    let head = head.to_vec();
    if !is_whitespace(rest) {
        return;
    }
    // and the trailing space of a comment before is in the whitespace token too
    let comment_before = prev
        .checked_sub(1)
        .filter(|&j| s.kind(j) == Kind::Comment && !trailing_space(&s.at(j).value).is_empty());
    let lead = comment_before.map_or(&[][..], |j| trailing_space(&s.at(j).value));
    let prev_value = [lead, rest].concat();
    let write = |s: &mut Stream, kept: &[u8]| {
        if let Some(j) = comment_before {
            let v = s.at(j).value.as_slice();
            let trimmed = v[..v.len() - trailing_space(v).len()].to_vec();
            s.set_value(j, trimmed);
        }
        s.set_value(prev, [&head[..], kept].concat());
    };
    let Some(last_newline) = prev_value.iter().rposition(|&c| c == b'\n') else {
        // comment after code on the same line, drop the space before it
        write(s, &[]);
        return;
    };
    let Some(next) = next_non_empty(s, i) else {
        return;
    };
    let next_value = s.at(next).value.as_slice();
    if !is_whitespace(next_value) || !next_value.contains(&b'\n') {
        return;
    }
    // comment on its own line, drop the line, and the blank lines above a closing brace
    let before_brace = next_non_empty(s, next).is_some_and(|j| is_plain_close_brace(s, j));
    let kept = if before_brace {
        &[][..]
    } else {
        &prev_value[..last_newline]
    };
    write(s, kept);
}

/// What rtrim() drops from the end of v.
fn trailing_space(v: &[u8]) -> &[u8] {
    let len = v
        .iter()
        .rev()
        .take_while(|&&c| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0b'))
        .count();
    &v[v.len() - len..]
}

/// Length of the space at the start of the whitespace token at i that
/// token_get_all puts in the "<?php" or "<?" right before it.
fn open_tag_space_len(s: &Stream, i: usize) -> usize {
    let is_open = i > 0
        && s.kind(i - 1) == Kind::OpenTag
        && !s.at(i - 1).value.starts_with(b"<?=")
        && !s
            .at(i - 1)
            .value
            .last()
            .is_some_and(|c| c.is_ascii_whitespace());
    let v = s.at(i).value.as_slice();
    if !is_open || s.kind(i) != Kind::Whitespace || v.is_empty() {
        return 0;
    }
    if v.starts_with(b"\r\n") { 2 } else { 1 }
}

fn next_non_empty(s: &Stream, i: usize) -> Option<usize> {
    (i + 1..s.len()).find(|&j| !s.at(j).value.is_empty())
}

/// A "}" PHP-CS-Fixer keeps as a plain brace: not one closing a group import,
/// a dynamic name like "$o->{$p}" or a property hook list.
fn is_plain_close_brace(s: &Stream, i: usize) -> bool {
    if !s.at(i).is(Kind::Punct, b"}") {
        return false;
    }
    let Some(open) = s.match_backward(i) else {
        return true;
    };
    let prev = s.prev_meaningful(open).map(|p| s.at(p).value.as_slice());
    let is_special =
        prev.is_some_and(|p| p.ends_with(b"\\") || matches!(p, b"$" | b"->" | b"?->" | b"::"));
    !is_special && !s.opens_property_hooks(open, false)
}
