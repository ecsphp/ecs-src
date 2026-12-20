use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_report::{Report, ReportOnly, joined, text};
use crate::token::Kind;

/// Reports "@throws" tags that do not match what the function throws.
pub struct FunctionCommentThrowTagSniff;

impl ReportOnly for FunctionCommentThrowTagSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentThrowTagSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_named_function(i)) {
            let scope = f.scopes().scopes[i];
            if scope.condition == Some(i)
                && let Some(close) = scope.closer
                && let Some(comment) = comment_end(f, i)
            {
                check_function(f, report, i, close, comment);
            }
        }
    }
}

/// The end of the doc comment before the function.
fn comment_end(f: &PhpcsFile, function: usize) -> Option<usize> {
    const MODIFIERS: &[&[u8]] = &[
        b"private",
        b"public",
        b"protected",
        b"abstract",
        b"static",
        b"final",
    ];
    let is_other = |i: usize| !f.is_space(i) && !f.is_any_keyword(i, MODIFIERS);
    let mut end = f.prev(function, is_other)?;
    while f.kind(end) == Kind::AttributeEnd
        && let Some(open) = f.partner(end)
    {
        end = f.prev(open, is_other)?;
    }
    (f.doc(end) == Some(DocPart::Close)).then_some(end)
}

fn check_function(f: &PhpcsFile, report: &mut Report, i: usize, close: usize, comment: usize) {
    let Some((thrown, unknown)) = thrown(f, i, close) else {
        return;
    };
    let mut tags: Vec<String> = Vec::new();
    for j in f.doc_opener(comment)..comment {
        if f.doc(j) == Some(DocPart::Tag)
            && f.orig(j) == b"@throws"
            && j + 2 < f.len()
            && f.doc(j + 2) == Some(DocPart::Text)
        {
            let name = text(f, j + 2);
            add_new(&mut tags, name.split(' ').next().unwrap_or_default());
        }
    }
    if tags.is_empty() {
        report.add(
            comment,
            "Missing",
            "Missing @throws tag in function comment",
        );
        return;
    }
    if thrown.is_empty() {
        return;
    }
    let (expected, found) = (thrown.len() + unknown, tags.len());
    if expected != found {
        let message =
            format!("Expected {expected} @throws tag(s) in function comment; {found} found");
        report.add(comment, "WrongNumber", message);
        return;
    }
    for name in thrown {
        if !tags.iter().any(|tag| tag.ends_with(&name)) {
            let message = format!("Missing @throws tag for \"{name}\" exception");
            report.add(comment, "Missing", message);
        }
    }
}

fn add_new(names: &mut Vec<String>, name: &str) {
    if !names.iter().any(|other| other == name) {
        names.push(name.to_string());
    }
}

/// The thrown classes, and how many others are thrown. None without a "throw".
fn thrown(f: &PhpcsFile, function: usize, close: usize) -> Option<(Vec<String>, usize)> {
    let mut names = Vec::new();
    let mut unknown = 0;
    let mut throws = false;
    let mut i = function;
    while i + 1 < close {
        i += 1;
        let is_function = f.is_keyword(i, b"function") && f.is_closure(i);
        if is_function || f.is_anonymous_class(i) {
            let end = f.scopes().scopes[i].closer;
            i = end.map_or(i, |end| i.max(end - 1));
            continue;
        }
        if !f.is_keyword(i, b"throw") {
            continue;
        }
        throws = true;
        let next = f.next_effective(i + 1);
        let is_new = f.is_keyword(next, b"new");
        if is_new || next.is_some_and(|next| is_class_name(f, next)) {
            let class = if is_new {
                next.and_then(|new| f.next_effective(new + 1))
            } else {
                next
            };
            if let Some(class) = class.filter(|&class| class < close && is_class_name(f, class)) {
                let name = text(f, class);
                let is_relative = name
                    .get(..10)
                    .is_some_and(|start| start.eq_ignore_ascii_case("namespace\\"));
                add_new(&mut names, if is_relative { &name[10..] } else { &name });
            }
        } else if let Some(variable) = next.filter(|&next| f.kind(next) == Kind::Variable) {
            for name in caught(f, function, i, variable).unwrap_or_default() {
                add_new(&mut names, &name);
            }
        } else {
            unknown += 1;
        }
    }
    throws.then_some((names, unknown))
}

fn is_class_name(f: &PhpcsFile, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"self", b"parent", b"true", b"false", b"null", b"exit", b"die",
    ];
    f.kind(i) == Kind::Ident
        && !WORDS
            .iter()
            .any(|word| f.orig(i).eq_ignore_ascii_case(word))
}

/// The classes of the catch before the "throw" at i, when it throws the same variable.
fn caught(f: &PhpcsFile, function: usize, i: usize, variable: usize) -> Option<Vec<String>> {
    let body = f.scopes().scopes[function].opener?;
    let catch = (body..i).rev().find(|&j| f.is_keyword(j, b"catch"))?;
    let close = f.scopes().paren_closer(catch)?;
    let open = f.partner(close)?;
    let name = (open..close).rev().find(|&j| f.kind(j) == Kind::Variable)?;
    if f.orig(name) != f.orig(variable) {
        return None;
    }
    let types = joined(f, open + 1..name);
    Some(
        types
            .split('|')
            .map(|name| name.trim().to_string())
            .collect(),
    )
}
