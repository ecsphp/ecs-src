use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::{Kind, Token};

use super::phpdoc_to_comment::{documents_code, is_file_header};

/// Turns comments with a tag before documented code into doc comments.
#[derive(Clone, Default)]
pub struct CommentToPhpdoc {
    /// Tags in lower case that make no doc comment of their comment.
    pub ignored_tags: Vec<Vec<u8>>,
}

impl Fixer for CommentToPhpdoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\CommentToPhpdocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/CommentToPhpdocFixer.php")
    }

    fn priority(&self) -> i32 {
        26
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(tags) = options.get("ignored_tags") {
            let tags = tags.as_array().unwrap_or_default().iter();
            let tags = tags.filter_map(Value::as_str);
            f.ignored_tags = tags.map(|tag| tag.to_lowercase().into_bytes()).collect();
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::Comment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::Comment
                || is_file_header(s, i)
                || !documents_code(s, i)
                || tags(&s.at(i).value).iter().any(|tag| suppresses(tag))
            {
                i += 1;
                continue;
            }
            let comments = block(s, i);
            let last = comments.last().copied().unwrap_or(i);
            let has_tag = comments.iter().any(|&c| {
                let tags = tags(&s.at(c).value);
                let first = tags.first().map(|tag| tag.to_ascii_lowercase());
                first.is_some_and(|tag| !self.ignored_tags.contains(&tag))
            });
            if let Some(doc) = doc_comment(s, &comments).filter(|_| has_tag) {
                s.replace_range(i, last, vec![Token::new(Kind::DocComment, doc)]);
                changed = true;
                i += 1;
            } else {
                i = last + 1;
            }
        }
        changed
    }
}

/// The line comments of one style from i on, without blank lines between them.
fn block(s: &Stream, i: usize) -> Vec<usize> {
    let mut comments = vec![i];
    let style = s.at(i).value[0];
    if !s.at(i).is_line_comment() {
        return comments;
    }
    for j in i + 1..s.len() {
        let t = s.at(j);
        let goes_on = match t.kind {
            Kind::Comment => t.is_line_comment() && t.value[0] == style,
            Kind::Whitespace => line_breaks(&t.value) < 2,
            _ => false,
        };
        if !goes_on {
            break;
        }
        if t.kind == Kind::Comment {
            comments.push(j);
        }
    }
    comments
}

fn line_breaks(v: &[u8]) -> usize {
    let breaks = v.iter().filter(|c| matches!(c, b'\n' | b'\r')).count();
    breaks - v.windows(2).filter(|pair| *pair == b"\r\n").count()
}

/// The comments as one doc comment, unless "*/" in their text would end it.
fn doc_comment(s: &Stream, comments: &[usize]) -> Option<Vec<u8>> {
    let texts: Vec<&[u8]> = comments.iter().map(|&c| text(&s.at(c).value)).collect();
    if texts.iter().any(|v| v.windows(2).any(|end| end == b"*/")) {
        return None;
    }
    let is_blank = |c: &u8| is_space(*c) || *c == 0x0b;
    let gap = |c: Option<&u8>| -> &[u8] { if c.is_none_or(is_blank) { b"" } else { b" " } };
    if let [v] = texts[..] {
        return Some([b"/**", gap(v.first()), v, gap(v.last()), b"*/"].concat());
    }
    let before = comments[0].checked_sub(1).map(|p| s.at(p));
    let space = before
        .filter(|t| t.kind == Kind::Whitespace)
        .map_or(&b""[..], |t| &t.value);
    let line_start = space.iter().rposition(|c| matches!(c, b'\n' | b'\r'));
    let indent = line_start.map_or(&b""[..], |br| &space[br + 1..]);
    let mut doc = b"/**\n".to_vec();
    for v in texts {
        doc.extend([indent, b" *", gap(v.first()), v, b"\n"].concat());
    }
    doc.extend([indent, b" */"].concat());
    Some(doc)
}

/// The comment without its markers.
fn text(v: &[u8]) -> &[u8] {
    if let Some(v) = v.strip_prefix(b"#").or_else(|| v.strip_prefix(b"//")) {
        return v;
    }
    let is_mark = |c: &u8| matches!(c, b'/' | b'*');
    let start = v.iter().position(|c| !is_mark(c)).unwrap_or(v.len());
    let end = v.iter().rposition(|c| !is_mark(c)).map_or(start, |p| p + 1);
    &v[start..end]
}

/// "phpstan-ignore", "codingStandards-suppress" and the like.
fn suppresses(tag: &[u8]) -> bool {
    let is_word = |c: &u8| *c == b'_' || c.is_ascii_alphanumeric();
    let word = tag.iter().take_while(|c| is_word(c)).count();
    let rest = &tag[word..];
    word > 0 && (rest.starts_with(b"-ignore") || rest.starts_with(b"-suppress"))
}

/// Names of the tags that start a line of the comment.
fn tags(v: &[u8]) -> Vec<&[u8]> {
    let mut tags = Vec::new();
    let mut i = 0;
    while i < v.len() {
        match tag_after_marker(v, i) {
            Some((start, end)) => {
                tags.push(&v[start..end]);
                i = end;
            }
            None => i += 1,
        }
    }
    tags
}

/// The tag after the comment marker or line break at i.
fn tag_after_marker(v: &[u8], i: usize) -> Option<(usize, usize)> {
    let skip = |from: usize, accepts: fn(u8) -> bool| {
        from + v[from..].iter().take_while(|&&c| accepts(c)).count()
    };
    let marker_end = match v[i] {
        b'#' => i + 1,
        b'/' if v.get(i + 1) == Some(&b'/') => i + 2,
        b'/' if v.get(i + 1) == Some(&b'*') => skip(i + 1, |c| c == b'*'),
        b'\n' | b'\r' => {
            let star = skip(i, is_space);
            star + usize::from(v.get(star) == Some(&b'*'))
        }
        _ => return None,
    };
    let at = skip(marker_end, is_space);
    if v.get(at) != Some(&b'@') {
        return None;
    }
    let end = skip(at + 1, |c| {
        matches!(c, b'_' | b'-' | b'\\') || c.is_ascii_alphanumeric()
    });
    let is_end = |&c: &u8| is_space(c) || matches!(c, b'(' | 0x0b);
    (end > at + 1 && v.get(end).is_none_or(is_end)).then_some((at + 1, end))
}
