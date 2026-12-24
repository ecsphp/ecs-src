use std::collections::BTreeMap;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::DocPart;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::slevomat_phpdoc::{Docs, NodeId, ParsedDoc, doc_closer, is_doc_open, trim};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::with_options::with_options;

/// Puts the blank lines around the description and annotations of a doc
/// comment, with the default options: one between the description and the
/// annotations, none elsewhere.
pub struct DocCommentSpacing;

/// The blank lines to keep, and the annotations that go together.
struct Options {
    before_first: i64,
    between_description: i64,
    between_types: i64,
    between_groups: i64,
    after_last: i64,
    groups: Vec<Vec<String>>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            before_first: 0,
            between_description: 1,
            between_types: 0,
            between_groups: 1,
            after_last: 0,
            groups: Vec::new(),
        }
    }
}

impl Options {
    fn from_config(options: &Value) -> Self {
        let default = Options::default();
        let int = |key: &str, default: i64| sniff_properties::int(options, key, default);
        let groups = sniff_properties::strings(options, "annotationsGroups").unwrap_or_default();
        Options {
            before_first: int("linesCountBeforeFirstContent", default.before_first),
            between_description: int(
                "linesCountBetweenDescriptionAndAnnotations",
                default.between_description,
            ),
            between_types: int(
                "linesCountBetweenDifferentAnnotationsTypes",
                default.between_types,
            ),
            between_groups: int("linesCountBetweenAnnotationsGroups", default.between_groups),
            after_last: int("linesCountAfterLastContent", default.after_last),
            groups: groups.iter().map(|group| group_names(group)).collect(),
        }
    }
}

/// The names of "@a, @b": trimmed, and each once.
fn group_names(group: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in group.split(',').map(str::trim) {
        if !name.is_empty() && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    names
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        with_options(DocCommentSpacing, Options::from_config(options), fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

fn fix_with(o: &Options, s: &mut Stream) -> bool {
    fix_file(s, |f| {
        let d = Docs::new(f);
        for open in 0..f.len() {
            if is_doc_open(f, open) {
                process(o, f, &d, open);
            }
        }
    })
}

struct Annotation<'a> {
    name: &'a str,
    start: usize,
    end: usize,
}

fn process(o: &Options, f: &PhpcsFixer, d: &Docs, open: usize) {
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

    before_first_content(o, f, open, first_start);
    between_description_and_annotations(o, f, open, first_start, first_end, first_annotation);
    if annotations.len() > 1 {
        if o.groups.is_empty() {
            between_different_types(o, f, open, &annotations);
        } else {
            check_groups(o, f, open, &annotations);
        }
    }
    after_last_content(o, f, open, closer, last_content_end);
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
fn lines(f: &PhpcsFixer, whitespace: &[u8]) -> i64 {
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
    count.saturating_sub(1) as i64
}

fn add_newline(f: &PhpcsFixer, i: usize) {
    f.replace(i, [f.text(i).as_slice(), f.eol].concat());
}

fn add_empty_lines(f: &PhpcsFixer, i: usize, count: i64, indentation: &[u8]) {
    for _ in 0..count {
        f.add(i, &[indentation, b" *", f.eol].concat());
    }
}

/// Clears the tokens between start and end.
fn remove_between(f: &PhpcsFixer, start: usize, end: usize) {
    f.remove(start + 1..end);
}

fn before_first_content(o: &Options, f: &PhpcsFixer, open: usize, first_start: usize) {
    let opener = f.content(open);
    let whitespace = [
        &opener[..opener.len().min(3)],
        &span(f, open + 1, first_start - 1),
    ]
    .concat();
    if lines(f, &whitespace) == o.before_first {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        f.change(open, first_start - 1, &[b"/**", f.eol].concat());
        add_empty_lines(f, open, o.before_first, &indentation);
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
    o: &Options,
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
    if lines(f, &whitespace) == o.between_description {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        add_newline(f, first_end);
        remove_between(f, first_end, first_annotation);
        add_empty_lines(f, first_end, o.between_description, &indentation);
        f.add_before(first_annotation, &[indentation.as_slice(), b" * "].concat());
    });
}

fn between_different_types(o: &Options, f: &PhpcsFixer, open: usize, annotations: &[Annotation]) {
    let indentation = f.indentation(open);
    let mut previous = &annotations[0];
    for a in &annotations[1..] {
        if a.name == previous.name
            || lines(f, &span(f, previous.end + 1, a.start - 1)) == o.between_types
        {
            previous = a;
            continue;
        }
        f.changeset(|| {
            remove_between(f, previous.end, a.start);
            add_newline(f, previous.end);
            add_empty_lines(f, previous.end, o.between_types, &indentation);
            f.add_before(a.start, &[indentation.as_slice(), b" * "].concat());
        });
        previous = a;
    }
}

/// The annotations on consecutive lines are a group.
fn check_groups(o: &Options, f: &PhpcsFixer, open: usize, annotations: &[Annotation]) {
    let mut groups: Vec<Vec<&Annotation>> = Vec::new();
    for a in annotations {
        match groups.last_mut() {
            Some(group)
                if group
                    .last()
                    .is_some_and(|p| f.line(p.end) + 1 == f.line(a.start)) =>
            {
                group.push(a);
            }
            _ => groups.push(vec![a]),
        }
    }
    check_groups_order(o, f, open, &groups, annotations);
    between_groups(o, f, open, &groups);
}

fn between_groups(o: &Options, f: &PhpcsFixer, open: usize, groups: &[Vec<&Annotation>]) {
    for pair in groups.windows(2) {
        let (Some(last), Some(first)) = (pair[0].last(), pair[1].first()) else {
            continue;
        };
        let between = f.line(first.start) as i64 - f.line(last.end) as i64 - 1;
        if between == o.between_groups {
            continue;
        }
        let indentation = f.indentation(open);
        f.changeset(|| {
            add_newline(f, last.end);
            remove_between(f, last.end, first.start);
            add_empty_lines(f, last.end, o.between_groups, &indentation);
            f.add_before(first.start, &[indentation.as_slice(), b" * "].concat());
        });
    }
}

/// Both hold the same annotations, in any order.
fn same_annotations(a: &[&Annotation], b: &[&Annotation]) -> bool {
    let starts = |list: &[&Annotation]| {
        let mut starts: Vec<usize> = list.iter().map(|a| a.start).collect();
        starts.sort_unstable();
        starts.dedup();
        starts
    };
    starts(a) == starts(b)
}

fn check_groups_order(
    o: &Options,
    f: &PhpcsFixer,
    open: usize,
    groups: &[Vec<&Annotation>],
    annotations: &[Annotation],
) {
    let sorted = sort_to_groups(o, annotations);
    let mut incorrect = false;
    let mut fix = false;
    // the place of a group among the sorted ones
    let mut positions: BTreeMap<usize, usize> = BTreeMap::new();
    let mut undefined = Vec::new();
    for (position, group) in groups.iter().enumerate() {
        let mut matched = false;
        for (sorted_position, sorted_group) in sorted.iter().enumerate() {
            if same_annotations(group, sorted_group) {
                positions.insert(position, sorted_position);
                matched = true;
                break;
            }
            if !is_group_defined(o, group) {
                undefined.push(position);
                matched = true;
                break;
            }
        }
        if !matched {
            incorrect = true;
            fix = true;
        }
    }

    if positions.is_empty() && undefined.len() > 1 {
        incorrect = true;
        fix = true;
    }

    if !incorrect {
        for position in undefined {
            let next = positions.values().copied().max().unwrap_or(0);
            positions.insert(position, next + 1);
        }
        let places: Vec<usize> = positions.values().copied().collect();
        fix |= !places.is_sorted();
    }

    for (position, group) in groups.iter().enumerate() {
        let Some(sorted_group) = positions.get(&position).and_then(|&at| sorted.get(at)) else {
            continue;
        };
        let is_same =
            |(n, a): (usize, &&Annotation)| sorted_group.get(n).is_some_and(|b| b.start == a.start);
        fix |= !group.iter().enumerate().all(is_same);
    }

    if !fix {
        return;
    }

    let (Some(first), Some(last)) = (
        groups.first().and_then(|group| group.first()),
        groups.last().and_then(|group| group.last()),
    ) else {
        return;
    };
    let indentation = f.indentation(open);

    let mut fixed = Vec::new();
    for (n, sorted_group) in sorted.iter().enumerate() {
        if n > 0 {
            for _ in 0..o.between_groups {
                fixed.extend_from_slice(&[indentation.as_slice(), b" *", f.eol].concat());
            }
        }
        for a in sorted_group {
            let content = span(f, a.start, a.end);
            let content = go_trim_space(&content);
            fixed.extend_from_slice(&[indentation.as_slice(), b" * ", content, f.eol].concat());
        }
    }

    let closer = doc_closer(f, open);
    let is_eol = |i: &usize| f.doc(*i) == Some(DocPart::Space) && f.content(*i) == f.eol;
    let eol_before = (open..first.start).rev().find(is_eol);
    let content_end = (last.end + 1..closer).find(is_eol).unwrap_or(last.end);

    f.changeset(|| match eol_before {
        None => f.change(open, content_end, &[b"/**", f.eol, &fixed].concat()),
        Some(eol_before) => f.change(eol_before + 1, content_end, &fixed),
    });
}

/// strings.TrimSpace of Go, for ASCII.
fn go_trim_space(v: &[u8]) -> &[u8] {
    let is_space = |c: &u8| matches!(c, b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r' | b' ');
    let start = v.iter().position(|c| !is_space(c)).unwrap_or(v.len());
    let end = v
        .iter()
        .rposition(|c| !is_space(c))
        .map_or(start, |i| i + 1);
    &v[start..end]
}

fn is_group_defined(o: &Options, group: &[&Annotation]) -> bool {
    let names = || o.groups.iter().flatten();
    group
        .iter()
        .any(|a| names().any(|name| is_matched(a.name, name)))
}

/// The annotations by the group of the options they are in, in its order of
/// names; the ones in no group go last.
fn sort_to_groups<'a>(
    o: &Options,
    annotations: &'a [Annotation<'a>],
) -> Vec<Vec<&'a Annotation<'a>>> {
    let mut by_position: BTreeMap<usize, Vec<&Annotation>> = BTreeMap::new();
    let mut in_none = Vec::new();
    for a in annotations {
        let is_in = |names: &Vec<String>| names.iter().any(|name| is_matched(a.name, name));
        match o.groups.iter().position(is_in) {
            Some(position) => by_position.entry(position).or_default().push(a),
            None => in_none.push(a),
        }
    }

    let mut out = Vec::new();
    for (position, mut group) in by_position {
        let names = &o.groups[position];
        let order = |name: &str| {
            // the last of the same names counts
            let exact = names.iter().rposition(|expected| expected == name);
            exact
                .or_else(|| {
                    names
                        .iter()
                        .position(|expected| in_namespace(expected, name))
                })
                .unwrap_or(0)
        };
        group.sort_by_key(|a| (order(a.name), a.start));
        out.push(group);
    }
    if !in_none.is_empty() {
        out.push(in_none);
    }
    out
}

fn in_namespace(namespace: &str, name: &str) -> bool {
    if let Some(prefix) = namespace.strip_suffix('*')
        && name.starts_with(prefix)
    {
        return true;
    }
    namespace.ends_with(['\\', '-', ':']) && name.starts_with(namespace)
}

fn is_matched(annotation_name: &str, name: &str) -> bool {
    annotation_name == name || in_namespace(name, annotation_name)
}

fn after_last_content(
    o: &Options,
    f: &PhpcsFixer,
    open: usize,
    closer: usize,
    last_content_end: usize,
) {
    if lines(f, &span(f, last_content_end + 1, closer)) == o.after_last {
        return;
    }
    let indentation = f.indentation(open);
    f.changeset(|| {
        remove_between(f, last_content_end, closer);
        add_newline(f, last_content_end);
        add_empty_lines(f, last_content_end, o.after_last, &indentation);
        f.add_before(closer, &[indentation.as_slice(), b" "].concat());
    });
}
