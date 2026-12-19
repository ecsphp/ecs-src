use crate::calls::relex;
use crate::class_like::{MemberKind, members};
use crate::doc_comments::{doc_before, is_doc};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{expand_tabs, line_end, spaces_to_tabs};
use crate::stream::Stream;

/// Writes the doc comment of a property over several lines.
pub struct DisallowOneLinePropertyDocComment;

impl Fixer for DisallowOneLinePropertyDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\DisallowOneLinePropertyDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/DisallowOneLinePropertyDocCommentSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_one_line = |i: usize| is_doc(s.at(i)) && !s.at(i).value.contains(&b'\n');
        if !(0..s.len()).any(is_one_line) {
            return false;
        }
        let mut docs: Vec<usize> = members(s)
            .iter()
            .filter(|member| member.kind == MemberKind::Property)
            .filter_map(|member| doc_before(s, member.index))
            .filter(|&doc| is_one_line(doc))
            .collect();
        docs.dedup();
        if docs.is_empty() {
            return false;
        }
        let eol = line_end(s);
        for doc in docs {
            let indent = spaces_to_tabs(&[indent_of(s, doc), b" ".to_vec()].concat());
            let v = split(&s.at(doc).value, &indent, eol);
            s.set_value(doc, v);
        }
        relex(s);
        true
    }
}

fn split(doc: &[u8], indent: &[u8], eol: &[u8]) -> Vec<u8> {
    let is_mark = |c: &u8| matches!(c, b'/' | b'*');
    let open = doc.iter().take_while(|c| is_mark(c)).count();
    let open = if open == doc.len() { open - 2 } else { open };
    let text = &doc[open..];
    let close = text.iter().rposition(|c| !is_mark(c)).map_or(0, |p| p + 1);
    let (text, close) = text.split_at(close);
    let spaces = text.iter().rev().take_while(|&&c| c == b' ').count();
    let text = &text[..text.len() - spaces];
    [&doc[..open], eol, indent, b"*", text, eol, indent, close].concat()
}

/// The last whitespace of the line before the doc comment, or a line break
/// before it.
fn indent_of(s: &Stream, doc: usize) -> Vec<u8> {
    let Some(i) = (0..doc).rev().find(|&i| s.is_phpcs_space(i)) else {
        return Vec::new();
    };
    let v = &s.at(i).value;
    let body = v.strip_suffix(b"\n").unwrap_or(v);
    let start = body.iter().rposition(|&c| c == b'\n').map_or(0, |p| p + 1);
    expand_tabs(&v[start..], 0).0
}
