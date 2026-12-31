use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_comments::starts_lower;
use crate::phpcs_file::{DocPart, PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::{CodingError, Report, find, text};
use crate::stream::Stream;

/// Lays out a doc comment: the "/**" and "*/" on lines of their own, a blank line
/// around the description and each group of tags, values of a group aligned.
pub struct DocCommentSniff;

impl Fixer for DocCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\DocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Commenting/DocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        find(self.name(), f, path, report_errors)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| f.doc(i) == Some(DocPart::Open), lay_out)
    }
}

fn is_tag(f: &PhpcsFile, i: usize) -> bool {
    f.doc(i) == Some(DocPart::Tag)
}

/// A text that is no "phpcs:ignore" or the like.
fn is_text(f: &PhpcsFile, i: usize) -> bool {
    f.doc(i) == Some(DocPart::Text) && !f.is_annotation(i)
}

fn has_content(f: &PhpcsFile, i: usize) -> bool {
    !matches!(f.doc(i), Some(DocPart::Space | DocPart::Star))
}

fn lay_out(f: &PhpcsFixer, start: usize) {
    let Some(end) = f.next(start + 1, |i| f.doc(i) == Some(DocPart::Close)) else {
        return;
    };
    if f.orig(end).is_empty() && end == f.len() - 1 {
        return;
    }
    let Some(short) = (start + 1..end).find(|&i| has_content(f, i)) else {
        return;
    };
    if f.line(short) == f.line(start) {
        f.changeset(|| {
            f.append(start, f.eol);
            f.prepend(short, b"* ");
        });
    }
    let last = f.prev(end, |i| has_content(f, i)).unwrap_or(start);
    if f.line(last) == f.line(end) {
        f.prepend(end, f.eol);
    } else if f.line(last) + 1 < f.line(end) {
        f.changeset(|| {
            for i in (last + 1..end).take_while(|&i| f.line(i + 1) != f.line(end)) {
                f.clear(i);
            }
        });
    }
    if is_text(f, short) {
        space_description(f, start, end, short);
    }

    let tags: Vec<usize> = (start + 1..end).filter(|&i| is_tag(f, i)).collect();
    let Some(&first) = tags.first() else {
        return;
    };
    let before = f.prev(first, |i| has_content(f, i)).unwrap_or(start);
    if f.line(first) != f.line(before) + 2 && before != start {
        one_blank_line(f, start, before, first);
    }
    for group in groups(f, &tags) {
        fix_group(f, start, end, &group);
    }
}

/// The description starts on the second line, and a blank line follows its first
/// paragraph.
fn space_description(f: &PhpcsFixer, start: usize, end: usize, short: usize) {
    let clear_lines = |from: usize, to: usize, last_line: usize| {
        f.changeset(|| {
            for i in (from..to).filter(|&i| f.line(i) != f.line(from)) {
                if f.line(i) == last_line {
                    break;
                }
                f.clear(i);
            }
        });
    };
    if f.line(short) != f.line(start) + 1 {
        clear_lines(start, short, f.line(short));
    }
    let last = last_of_paragraph(f, short, end);
    let long = (last + 1..end - 1).find(|&i| has_content(f, i));
    if let Some(long) = long.filter(|&i| is_text(f, i) && f.line(i) != f.line(last) + 2) {
        clear_lines(last, long, f.line(long) - 1);
    }
}

/// The last text on the lines that follow the one at start.
fn last_of_paragraph(f: &PhpcsFile, start: usize, end: usize) -> usize {
    let mut last = start;
    for i in (start + 1..end).filter(|&i| is_text(f, i)) {
        if f.line(i) != f.line(last) + 1 {
            break;
        }
        last = i;
    }
    last
}

/// Puts one blank line between the tokens.
fn one_blank_line(f: &PhpcsFixer, start: usize, before: usize, after: usize) {
    f.changeset(|| {
        for i in (before + 1..after).take_while(|&i| f.line(i) != f.line(after)) {
            f.clear(i);
        }
        let indent = spaces(f.column(start));
        f.append(before, &[f.eol, &indent, b"*", f.eol].concat());
    });
}

/// The tags with no blank line in between.
fn groups(f: &PhpcsFile, tags: &[usize]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (n, &tag) in tags.iter().enumerate() {
        let continues = n > 0 && {
            let text = (tags[n - 1]..tag).rev().find(|&i| is_text(f, i));
            f.line(text.unwrap_or(tags[n - 1])) + 1 == f.line(tag)
        };
        match groups.last_mut().filter(|_| continues) {
            Some(group) => group.push(tag),
            None => groups.push(vec![tag]),
        }
    }
    groups
}

fn fix_group(f: &PhpcsFixer, start: usize, end: usize, group: &[usize]) {
    let width = group.iter().map(|&tag| f.length(tag)).max().unwrap_or(0);
    let last = group[group.len() - 1];
    let is_next =
        |&i: &usize| is_tag(f, i) || (f.doc(i) == Some(DocPart::Text) && f.is_annotation(i));
    if let Some(next) = (last + 3..end).find(is_next)
        && let Some(before) = f.prev(next, |i| is_tag(f, i) || is_text(f, i))
        && f.line(next) != f.line(before) + 2
    {
        one_blank_line(f, start, before, next);
    }
    for &tag in group {
        let text = (tag..end).find(|&i| is_text(f, i));
        if text.is_some_and(|text| f.line(text) == f.line(tag)) {
            let required = width - f.length(tag) + 1;
            if f.length(tag + 1) != required {
                f.replace(tag + 1, spaces(required));
            }
        }
    }
}

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    for start in (0..f.len()).filter(|&i| f.doc(i) == Some(DocPart::Open)) {
        let Some(end) = f.next(start + 1, |i| f.doc(i) == Some(DocPart::Close)) else {
            continue;
        };
        if f.orig(end).is_empty() && end == f.len() - 1 {
            continue;
        }
        let Some(short) = (start + 1..end).find(|&i| has_content(f, i)) else {
            report.add(start, "Empty", "Doc comment is empty");
            continue;
        };
        if is_text(f, short) {
            report_description(f, report, end, short);
        } else {
            let message = "Missing short description in doc comment";
            report.add(start, "MissingShort", message);
        }
        let tags: Vec<usize> = (start + 1..end).filter(|&i| is_tag(f, i)).collect();
        report_groups(f, report, &tags);
        for (n, &tag) in tags.iter().enumerate().skip(1) {
            let is_same = |&other: &usize| f.orig(other) == f.orig(tag);
            if !is_same(&tags[n - 1]) && tags[..n].iter().any(is_same) {
                let message = "Tags must be grouped together in a doc comment";
                report.add(tag, "TagsNotGrouped", message);
            }
        }
    }
}

fn report_description(f: &PhpcsFile, report: &mut Report, end: usize, short: usize) {
    if starts_lower(f.content(short)) {
        let message = "Doc comment short description must start with a capital letter";
        report.add(short, "ShortNotCapital", message);
    }
    let last = last_of_paragraph(f, short, end);
    let long = (last + 1..end - 1).find(|&i| has_content(f, i));
    if let Some(long) = long.filter(|&i| is_text(f, i) && starts_lower(f.content(i))) {
        let message = "Doc comment long description must start with a capital letter";
        report.add(long, "LongNotCapital", message);
    }
}

/// The @param tags are in the first group, without other tags.
fn report_groups(f: &PhpcsFile, report: &mut Report, tags: &[usize]) {
    let is_param = |tag: usize| f.orig(tag) == b"@param";
    let groups = groups(f, tags);
    let has_param = |group: &Vec<usize>| group.iter().any(|&tag| is_param(tag));
    let Some(first) = groups.iter().position(has_param) else {
        return;
    };
    for (n, group) in groups.iter().enumerate() {
        for &tag in group {
            if n != first && is_param(tag) {
                let message = "Parameter tags must be grouped together in a doc comment";
                report.add(tag, "ParamGroup", message);
            } else if n == first && !is_param(tag) {
                let message = format!(
                    "Tag {} cannot be grouped with parameter tags in a doc comment",
                    text(f, tag)
                );
                report.add(tag, "NonParamGroup", message);
            }
        }
    }
    if first > 0 {
        let message = "Parameter tags must be defined first in a doc comment";
        report.add(groups[first][0], "ParamNotFirst", message);
    }
}
