use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::leading_space_len;
use crate::token::Kind;

/// Writes a tag on its own line as annotation: "{@deprecated}" -> "@deprecated".
pub struct PhpdocTagType;

impl Fixer for PhpdocTagType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) == Kind::DocComment
                && let Some(v) = without_braces(&s.at(i).value)
            {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

#[rustfmt::skip]
const TAGS: &[&str] = &[
    "api", "author", "copyright", "deprecated", "example", "global", "inheritdoc",
    "internal", "license", "method", "package", "param", "property", "return",
    "see", "since", "throws", "todo", "uses", "var", "version",
];

fn without_braces(v: &[u8]) -> Option<Vec<u8>> {
    let tags = find_tags(v);
    let mut out = v.to_vec();
    for (k, &(start, end)) in tags.iter().enumerate().rev() {
        let Some(tag) = inline_tag(&v[start..end]) else {
            continue;
        };
        let before = &v[k.checked_sub(1).map_or(0, |p| tags[p].1)..start];
        let after = &v[end..tags.get(k + 1).map_or(v.len(), |next| next.0)];
        if !has_text_before(before) && !has_text_after(after) {
            out.splice(start..end, tag.iter().copied());
        }
    }
    (out != v).then_some(out)
}

/// Start and end of each known tag: to the end of its line, or the space before "*/".
fn find_tags(v: &[u8]) -> Vec<(usize, usize)> {
    let mut tags = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let name = i + 1 + usize::from(v[i..].starts_with(b"{@"));
        let is_tag = (v[i] == b'@' || name == i + 2)
            && TAGS.iter().any(|tag| {
                v.get(name..name + tag.len())
                    .is_some_and(|word| word.eq_ignore_ascii_case(tag.as_bytes()))
            });
        if !is_tag {
            i += 1;
            continue;
        }
        let end = (name..v.len()).find(|&k| {
            let space = leading_space_len(&v[k..]);
            v[k] == b'\n' || (space > 0 && v[k + space..].starts_with(b"*/"))
        });
        let Some(end) = end else {
            break;
        };
        tags.push((i, end));
        i = end;
    }
    tags
}

/// The "@tag" of "{@tag text}". Several tags on one line stay.
fn inline_tag(v: &[u8]) -> Option<&[u8]> {
    let tag = v.strip_prefix(b"{")?.strip_suffix(b"}")?;
    let len = (2..tag.len())
        .find(|&k| {
            let space = leading_space_len(&tag[k..]);
            space > 0 && k + space < tag.len()
        })
        .unwrap_or(tag.len());
    let name = tag.get(1..len)?;
    let is_known = TAGS
        .iter()
        .any(|known| known.as_bytes().eq_ignore_ascii_case(name));
    let mut depth = 0;
    let is_one_tag = tag.iter().all(|&c| {
        depth += i32::from(c == b'{') - i32::from(c == b'}');
        depth >= 0
    });
    (is_known && is_one_tag).then_some(tag)
}

/// The line without its " * ".
fn line_text(line: &[u8]) -> &[u8] {
    let text = &line[leading_space_len(line)..];
    let text = text.strip_prefix(b"*").unwrap_or(text);
    &text[leading_space_len(text)..]
}

fn has_text_before(v: &[u8]) -> bool {
    v.strip_prefix(b"/**")
        .unwrap_or(v)
        .split(|&c| c == b'\n')
        .filter_map(|line| line_text(line).first())
        .any(|&c| c != b'@')
}

fn has_text_after(v: &[u8]) -> bool {
    v.strip_suffix(b"*/")
        .unwrap_or(v)
        .split(|&c| c == b'\n')
        .skip(1)
        .find_map(|line| line_text(line).first())
        .is_some_and(|&c| c != b'@')
}
