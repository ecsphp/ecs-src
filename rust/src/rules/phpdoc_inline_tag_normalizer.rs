use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;

/// Normalizes inline tags: "@{link X}" and "{{ @link  X }}" -> "{@link X}".
pub struct PhpdocInlineTagNormalizer;

impl Fixer for PhpdocInlineTagNormalizer {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocInlineTagNormalizerFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in doc
                .lines
                .iter_mut()
                .filter(|line| line.content.contains(&b'}'))
            {
                let content = normalize(&line.content);
                changed |= content != line.content;
                line.content = content;
            }
            changed
        })
    }
}

const TAGS: &[&[u8]] = &[
    b"example",
    b"id",
    b"internal",
    b"inheritdoc",
    b"inheritdocs",
    b"link",
    b"source",
    b"toc",
    b"tutorial",
];

fn normalize(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if let Some((tag, text, len)) = inline_tag(&v[i..]) {
            out.extend_from_slice(b"{@");
            out.extend_from_slice(tag);
            if !text.is_empty() {
                out.push(b' ');
                out.extend_from_slice(text);
            }
            out.push(b'}');
            i += len;
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}

/// The tag and text of the inline tag v starts with, and its length.
fn inline_tag(v: &[u8]) -> Option<(&[u8], &[u8], usize)> {
    let count =
        |from: usize, accepts: fn(&u8) -> bool| v[from..].iter().take_while(|c| accepts(c)).count();
    let is_blank = |c: &u8| matches!(c, b' ' | b'\t');
    let mut at = if v.starts_with(b"@{") {
        1 + count(1, |&c| c == b'{')
    } else if v.starts_with(b"{") {
        let braces = count(0, |&c| c == b'{');
        let at = braces + count(braces, is_blank);
        if v.get(at) != Some(&b'@') {
            return None;
        }
        at + 1
    } else {
        return None;
    };
    at += count(at, is_blank);
    let text = at + count(at, |&c| c == b'_' || c.is_ascii_alphanumeric());
    let tag = &v[at..text];
    if !TAGS.iter().any(|name| name.eq_ignore_ascii_case(tag)) {
        return None;
    }
    let end = text + count(text, |&c| c != b'}');
    let braces = count(end, |&c| c == b'}');
    (braces > 0).then(|| (tag, trim_space(&v[text..end]), end + braces))
}
