use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use std::cmp::Ordering;

use crate::doc_lines::{annotations, split_lines};
use crate::text::{char_at, is_hspace, is_pcre_space, skip_chars};
use crate::token::Kind;
use crate::type_expression::{callable_end, members, name, parse_types, skip_hspace, sort_types};

/// Sorts the members of phpdoc types, null first.
pub struct PhpdocTypesOrder;

impl Fixer for PhpdocTypesOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypesOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut lines = split_lines(&s.at(i).value);
            for annotation in annotations(&lines) {
                let lines = &mut lines[annotation.start..=annotation.end];
                let tag = first_tag(&lines[0]);
                if !TYPED_TAGS.contains(&tag.as_slice()) {
                    continue;
                }
                sort_annotation(lines, &tag);
                if tag == b"method" {
                    sort_signature(&mut lines[0]);
                }
            }
            let v = lines.concat();
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Annotation::TAGS_WITH_TYPES
const TYPED_TAGS: &[&[u8]] = &[
    b"extends",
    b"implements",
    b"method",
    b"param",
    b"param-out",
    b"phpstan-import-type",
    b"phpstan-type",
    b"phpstan-var",
    b"property",
    b"property-read",
    b"property-write",
    b"psalm-import-type",
    b"psalm-type",
    b"psalm-var",
    b"return",
    b"throws",
    b"type",
    b"var",
];

/// Leading "(", "?" and "\" do not count.
fn compare(a: &[u8], b: &[u8]) -> Ordering {
    let key = |v: &[u8]| {
        let start = v.iter().take_while(|&&c| c == b'(').count();
        let v = v[start..].strip_prefix(b"?").unwrap_or(&v[start..]);
        let v = v.strip_prefix(b"\\").unwrap_or(v).to_ascii_lowercase();
        (v != b"null", v)
    };
    key(a).cmp(&key(b))
}

/// The first "@name" that space or the end follows.
fn first_tag(line: &[u8]) -> Vec<u8> {
    let is_name = |c: &&u8| matches!(c, b'_' | b'-') || c.is_ascii_alphanumeric();
    let ats = line.iter().enumerate().filter(|&(_, &c)| c == b'@');
    ats.map(|(at, _)| {
        let len = line[at + 1..].iter().take_while(is_name).count();
        (at + 1, at + 1 + len)
    })
    .find(|&(start, end)| end > start && char_at(line, end).is_none_or(is_pcre_space))
    .map_or_else(Vec::new, |(start, end)| line[start..end].to_vec())
}

/// Sorts the type after the tag, which may span several lines.
fn sort_annotation(lines: &mut [Vec<u8>], tag: &[u8]) {
    let content = lines.concat();
    let Some(types) = types_of(&content, tag) else {
        return;
    };
    let Some(sorted) = sort_types(types, compare) else {
        return;
    };
    let glue = members(types).1.unwrap_or(b'|');
    let sorted = members(&sorted).0.join(&glue);
    let old = split_lines(types);
    let new = split_lines(&sorted);
    if sorted == types || old.len() != new.len() {
        return;
    }
    for ((line, old), new) in lines.iter_mut().zip(old).zip(new) {
        if let Some(at) = line.windows(old.len()).position(|part| part == old) {
            line.splice(at..at + old.len(), new);
        }
    }
}

fn types_of<'a>(content: &'a [u8], tag: &[u8]) -> Option<&'a [u8]> {
    let mut i = skip_hspace(content, 0);
    if content.starts_with(b"/**") {
        i = 3;
    } else if content.get(i) != Some(&b'*') {
        return None;
    }
    i = skip_chars(content, i, |c| c == '*' || is_hspace(c));
    let after_tag = i + 1 + tag.len();
    if content.get(i) != Some(&b'@') || content.get(i + 1..after_tag) != Some(tag) {
        return None;
    }
    let start = skip_hspace(content, after_tag);
    let end = parse_types(content, start)
        .filter(|_| start > after_tag)?
        .end;
    let ends = |at: usize| {
        char_at(content, at).is_some_and(|c| matches!(c, '.' | '$') || is_pcre_space(c))
    };
    let fits = end == content.len()
        || content[end] == b'*'
        || ends(end)
        || (content[end] == b'&' && ends(end + 1));
    fits.then(|| &content[start..end])
}

/// Sorts the types in the signature of "@method type name(type $a)".
fn sort_signature(line: &mut Vec<u8>) {
    const TAG: &[u8] = b"@method";
    let after_space = |i: usize| Some(skip_hspace(line, i)).filter(|&start| start > i);
    let signature = (0..line.len())
        .filter(|&star| line[star] == b'*')
        .map(|star| skip_hspace(line, star + 1))
        .filter(|&at| line[at..].starts_with(TAG))
        .find_map(|at| {
            let types = parse_types(line, after_space(at + TAG.len())?)?;
            let start = after_space(types.end)?;
            let end = callable_end(line, name(line, start)?)?;
            Some((start, end, sort_types(&line[start..end], compare)?))
        });
    if let Some((start, end, sorted)) = signature {
        line.splice(start..end, sorted);
    }
}
