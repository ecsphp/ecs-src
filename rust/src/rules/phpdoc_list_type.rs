use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::char_at;
use crate::token::Kind;

use super::phpdoc_array_type::{edit_types, is_typed_tag};
use crate::docblock::DocLine;

/// Writes phpdoc arrays without a key type as lists: "array<int>" -> "list<int>".
pub struct PhpdocListType;

impl Fixer for PhpdocListType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocListTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocListTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = edit_types(s, to_list);
        for i in 0..s.len() {
            if s.kind(i) == Kind::DocComment
                && let Some(v) = with_lists_over_lines(&s.at(i).value)
            {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// The doc comment with lists in the types that take more lines.
fn with_lists_over_lines(doc: &[u8]) -> Option<Vec<u8>> {
    let mut out = doc.to_vec();
    let mut line_start = 0;
    while let Some(len) = out[line_start..].iter().position(|&c| c == b'\n') {
        let line_end = line_start + len;
        let line = &out[line_start..line_end];
        let marks = line
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t' | b'*' | b'/'))
            .count();
        let types = DocLine::new(&line[marks..])
            .tag()
            .filter(|(tag, _)| is_typed_tag(tag))
            .map(|(_, start)| line_start + marks + start);
        if let Some(start) = types
            && let Some(end) = types_end(&out, start).filter(|&end| end > line_end)
            && let Some(new) = to_list(&out[start..end])
        {
            out.splice(start..end, new);
        }
        line_start += out[line_start..]
            .iter()
            .position(|&c| c == b'\n')
            .map_or(len, |br| br + 1);
    }
    (out != doc).then_some(out)
}

/// The end of the types at start, with all their brackets closed.
fn types_end(v: &[u8], start: usize) -> Option<usize> {
    let mut depth = 0;
    let mut quote = None;
    for (i, &c) in v.iter().enumerate().skip(start) {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, b'\'' | b'"') => quote = Some(c),
            (None, b'<' | b'{' | b'(' | b'[') => depth += 1,
            (None, b'>' | b'}' | b')' | b']') => depth -= 1,
            (None, b' ' | b'\t' | b'\r' | b'\n') if depth == 0 => return Some(i),
            (None, b'@') => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    None
}

fn to_list(ty: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(ty.len());
    let mut i = 0;
    let mut after_word = false;
    while let Some(c) = char_at(ty, i) {
        let is_array = !after_word
            && ty[i..].len() > 5
            && ty[i..i + 5].eq_ignore_ascii_case(b"array")
            && has_one_argument(&ty[i + 5..]);
        if is_array {
            out.extend_from_slice(b"list");
            i += 5;
            after_word = true;
            continue;
        }
        let len = match c {
            char::REPLACEMENT_CHARACTER => 1,
            c => c.len_utf8(),
        };
        out.extend_from_slice(&ty[i..i + len]);
        after_word = c == '_' || c.is_alphanumeric();
        i += len;
    }
    (out != ty).then_some(out)
}

/// "<type>", where commas only stand in inner generics:
/// /^<(?:[^,<]|<[^>]+>)+(>|\{|\()/
fn has_one_argument(v: &[u8]) -> bool {
    if v[0] != b'<' {
        return false;
    }
    let mut i = 1;
    while let Some(&c) = v.get(i) {
        if c == b',' {
            return false;
        }
        if i > 1 && matches!(c, b'>' | b'{' | b'(') {
            return true;
        }
        if c == b'<' {
            match v[i + 1..].iter().position(|&c| c == b'>') {
                Some(len) if len > 0 => i += len + 1,
                _ => return false,
            }
        }
        i += 1;
    }
    false
}
