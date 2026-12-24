use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::trim_space;

/// Normalizes inline tags: "@{link X}" and "{{ @link  X }}" -> "{@link X}".
/// The tags option lists the tags to normalize.
#[derive(Clone, Default)]
pub struct PhpdocInlineTagNormalizer {
    pub tags: Option<Vec<Vec<u8>>>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(list) = options.get("tags").and_then(Value::as_array) {
            let tags = list.iter().filter_map(Value::as_str);
            f.tags = Some(tags.map(|tag| tag.as_bytes().to_vec()).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let tags: Vec<&[u8]> = match &self.tags {
            None => TAGS.to_vec(),
            Some(tags) => tags.iter().map(Vec::as_slice).collect(),
        };
        if tags.is_empty() {
            return false;
        }
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in doc
                .lines
                .iter_mut()
                .filter(|line| line.content.contains(&b'}'))
            {
                let content = normalize(&line.content, &tags);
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

fn normalize(v: &[u8], tags: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if let Some((tag, text, len)) = inline_tag(&v[i..], tags) {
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
fn inline_tag<'a>(v: &'a [u8], tags: &[&[u8]]) -> Option<(&'a [u8], &'a [u8], usize)> {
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
    let is_word = |i: usize| {
        v.get(i)
            .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric())
    };
    // the first tag that ends at a word boundary
    let text = tags.iter().find_map(|tag| {
        let end = at + tag.len();
        let is_tag = v.get(at..end)?.eq_ignore_ascii_case(tag);
        (is_tag && is_word(end - 1) != is_word(end)).then_some(end)
    })?;
    let tag = &v[at..text];
    let end = text + count(text, |&c| c != b'}');
    let braces = count(end, |&c| c == b'}');
    (braces > 0).then(|| (tag, trim_space(&v[text..end]), end + braces))
}
