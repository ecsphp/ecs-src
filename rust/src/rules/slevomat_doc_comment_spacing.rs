use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_file::DocPart;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::slevomat_phpdoc::{Docs, NodeId, ParsedDoc, doc_closer, is_doc_open, trim};
use crate::stream::Stream;

const BEFORE_FIRST: usize = 0;
const BETWEEN_DESCRIPTION: usize = 1;
const BETWEEN_TYPES: usize = 0;
const AFTER_LAST: usize = 0;

/// Puts the blank lines around the description and annotations of a doc
/// comment, with the default options: one between the description and the
/// annotations, none elsewhere.
pub struct DocCommentSpacing;

impl Fixer for DocCommentSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/DocCommentSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// PhpdocSeparation changes the same blank lines back.
    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let d = Docs::new(f);
            for open in 0..f.len() {
                if is_doc_open(f, open) {
                    process(f, &d, open);
                }
            }
        })
    }
}

struct Annotation<'a> {
    name: &'a str,
    start: usize,
    end: usize,
}

fn process(f: &PhpcsFixer, d: &Docs, open: usize) {
    if d.is_inline(open) {
        return;
    }
    let closer = doc_closer(f, open);
    let has_content =
        (open + 1..closer).any(|i| !matches!(f.doc(i), Some(DocPart::Space | DocPart::Star)));
    if !has_content {
        return;
    }
    let Some(p) = d.parse(open) else {
        return;
    };
    let Some(&first) = p.tree.list(p.root, 0).first() else {
        return;
    };
    let (first_start, first_end) = annotation_pointers(f, &p, first);

    let mut annotations: Vec<Annotation> = p
        .annotations
        .iter()
        .map(|a| {
            let (start, end) = annotation_pointers(f, &p, a.node);
            Annotation {
                name: &a.name,
                start,
                end,
            }
        })
        .collect();
    annotations.sort_by_key(|a| a.start);

    let first_annotation = annotations.first().map(|a| a.start);
    let last_content_end = annotations.last().map_or(first_end, |a| a.end);

    before_first_content(f, open, first_start);
    between_description_and_annotations(f, open, first_start, first_end, first_annotation);
    if annotations.len() > 1 {
        between_different_types(f, open, &annotations);
    }
    after_last_content(f, open, closer, last_content_end);
}

/// The start and end tokens of a node of the parsed doc comment.
fn annotation_pointers(f: &PhpcsFixer, p: &ParsedDoc, node: NodeId) -> (usize, usize) {
    let n = p.tree.node(node);
    let (node_start, node_end) = (n.start.unwrap_or(0), n.end.unwrap_or(0));
    let line = f.line(p.open) + p.toks[node_start].line - 1;
    let search = (p.open + 1..p.close)
        .find(|&i| f.line(i) == line)
        .unwrap_or(p.open + 1);
    let is_annotation = |i: usize| matches!(f.doc(i), Some(DocPart::Tag | DocPart::Text));
    let mut start = search;
    while start < f.len() && !is_annotation(start) {
        start += 1;
    }
    let text: String = p
        .toks
        .get(node_start..=node_end)
        .unwrap_or_default()
        .iter()
        .map(|t| t.v.as_str())
        .collect();
    let length = trim(&text).len();
    let mut end = start;
    let mut content = 0;
    for i in start..f.len() {
        content += f.content(i).len();
        if content >= length {
            end = i;
            break;
        }
    }
    end = end.min(f.len() - 1);
    while end > 0 && !is_annotation(end) {
        end -= 1;
    }
    (start.min(f.len() - 1), end)
}

/// The text of the tokens from start to end, both included.
fn span(f: &PhpcsFixer, start: usize, end: usize) -> Vec<u8> {
    (start..=end.min(f.len().saturating_sub(1)))
        .flat_map(|i| f.content(i).to_vec())
        .collect()
}

/// max(substr_count(whitespace, eol) - 1, 0).
fn lines(f: &PhpcsFixer, whitespace: &[u8]) -> usize {
    let eol = f.eol;
    let mut count: usize = 0;
    let mut i = 0;
    while i + eol.len() <= whitespace.len() {
        if &whitespace[i..i + eol.len()] == eol {
            count += 1;
            i += eol.len();
        } else {
            i += 1;
        }
    }
    count.saturating_sub(1)
}

fn add_newline(f: &PhpcsFixer, i: usize) {
    f.replace(i, [f.text(i).as_slice(), f.eol].concat());
}

fn add_empty_lines(f: &PhpcsFixer, i: usize, count: usize, indentation: &[u8]) {
    for _ in 0..count {
        f.add(i, &[indentation, b" *", f.eol].concat());
    }
}

/// Clears the tokens between start and end.
fn remove_between(f: &PhpcsFixer, start: usize, end: usize) {
    f.remove(start + 1..end);
}

fn before_first_content(f: &PhpcsFixer, open: usize, first_start: usize) {
    let opener = f.content(open);
    let whitespace = [
        &opener[..opener.len().min(3)],
        &span(f, open + 1, first_start - 1),
    ]
    .concat();
    if lines(f, &whitespace) == BEFORE_FIRST {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        f.change(open, first_start - 1, &[b"/**", f.eol].concat());
        add_empty_lines(f, open, BEFORE_FIRST, &indentation);
        f.add_before(first_start, &[indentation.as_slice(), b" * "].concat());
    });
}

/// `\s+$` of Go's regexp.
fn trailing_whitespace(v: &[u8]) -> &[u8] {
    let is_space = |c: &u8| matches!(c, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ');
    let start = v.iter().rposition(|c| !is_space(c)).map_or(0, |i| i + 1);
    &v[start..]
}

fn between_description_and_annotations(
    f: &PhpcsFixer,
    open: usize,
    first_start: usize,
    first_end: usize,
    first_annotation: Option<usize>,
) {
    let Some(first_annotation) = first_annotation.filter(|&a| a != first_start) else {
        return;
    };
    let whitespace = [
        trailing_whitespace(f.content(first_end)),
        &span(f, first_end + 1, first_annotation - 1),
    ]
    .concat();
    if lines(f, &whitespace) == BETWEEN_DESCRIPTION {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        add_newline(f, first_end);
        remove_between(f, first_end, first_annotation);
        add_empty_lines(f, first_end, BETWEEN_DESCRIPTION, &indentation);
        f.add_before(first_annotation, &[indentation.as_slice(), b" * "].concat());
    });
}

fn between_different_types(f: &PhpcsFixer, open: usize, annotations: &[Annotation]) {
    let indentation = f.indentation(open);
    let mut previous = &annotations[0];
    for a in &annotations[1..] {
        if a.name == previous.name
            || lines(f, &span(f, previous.end + 1, a.start - 1)) == BETWEEN_TYPES
        {
            previous = a;
            continue;
        }
        f.changeset(|| {
            remove_between(f, previous.end, a.start);
            add_newline(f, previous.end);
            add_empty_lines(f, previous.end, BETWEEN_TYPES, &indentation);
            f.add_before(a.start, &[indentation.as_slice(), b" * "].concat());
        });
        previous = a;
    }
}

fn after_last_content(f: &PhpcsFixer, open: usize, closer: usize, last_content_end: usize) {
    if lines(f, &span(f, last_content_end + 1, closer)) == AFTER_LAST {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        remove_between(f, last_content_end, closer);
        add_newline(f, last_content_end);
        add_empty_lines(f, last_content_end, AFTER_LAST, &indentation);
        f.add_before(closer, &[indentation.as_slice(), b" "].concat());
    });
}
