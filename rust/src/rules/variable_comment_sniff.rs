use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_comments::{has_text, suggest_types, type_len};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::{CodingError, Report, find};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the types in the @var of a property the long way: "int" becomes "integer".
pub struct VariableCommentSniff;

impl Fixer for VariableCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\VariableCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/VariableCommentSniff.php")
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
        fix_tokens(s, is_property, fix_type)
    }
}

fn is_property(f: &PhpcsFile, i: usize) -> bool {
    let open = f.toks[i].outer.filter(|&open| f.is(open, b"{"));
    let owner = open.and_then(|open| f.brace_owner(open));
    f.kind(i) == Kind::Variable && owner.is_some_and(|owner| f.is_class_like(owner))
}

fn fix_type(f: &PhpcsFixer, i: usize) {
    let Some(doc) = doc_comment(f, i) else {
        return;
    };
    let is_var = |&j: &usize| f.doc(j) == Some(DocPart::Tag) && f.orig(j) == b"@var";
    let Some(text) = (doc..i).find(is_var).map(|tag| tag + 2) else {
        return;
    };
    if f.doc(text) != Some(DocPart::Text) || f.line(text) != f.line(text - 2) {
        return;
    }
    let (types, rest) = f.orig(text).split_at(type_len(f.orig(text), false));
    let suggested = suggest_types(types);
    if suggested != types {
        let rest = if rest.starts_with(b" ") { rest } else { b"" };
        f.replace(text, [&suggested, rest].concat());
    }
}

/// The start of the doc comment of the property at i.
fn doc_comment(f: &PhpcsFile, i: usize) -> Option<usize> {
    let end = before_declaration(f, i).filter(|&end| f.kind(end) == Kind::DocComment)?;
    Some(f.doc_opener(end))
}

/// What is before the modifiers and the type of the property at i.
fn before_declaration(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 {
        j -= 1;
        match f.kind(j) {
            Kind::Whitespace | Kind::Ident => {}
            Kind::AttributeEnd => j = f.partner(j)?,
            Kind::Punct if f.is_any(j, &[b"?", b"|", b"&", b"(", b")", b"\\"]) => {}
            Kind::Keyword if is_modifier_or_type(f, j) => {}
            _ => return Some(j),
        }
    }
    None
}

fn is_modifier_or_type(f: &PhpcsFile, i: usize) -> bool {
    f.is_any_keyword(
        i,
        &[
            b"public",
            b"private",
            b"protected",
            b"public(set)",
            b"private(set)",
            b"protected(set)",
            b"var",
            b"static",
            b"readonly",
            b"final",
            b"abstract",
            b"array",
        ],
    )
}

fn report_errors(f: &PhpcsFile, report: &mut Report) {
    for i in (0..f.len()).filter(|&i| is_property(f, i)) {
        let end = before_declaration(f, i);
        if end.is_some_and(|end| f.is_plain_comment(end)) {
            let message = "You must use \"/**\" style comments for a member variable comment";
            report.add(i, "WrongStyle", message);
            continue;
        }
        let Some(end) = end.filter(|&end| f.doc(end) == Some(DocPart::Close)) else {
            report.add(i, "Missing", "Missing member variable doc comment");
            continue;
        };
        let tags: Vec<usize> = (f.doc_opener(end)..end)
            .filter(|&j| f.doc(j) == Some(DocPart::Tag))
            .collect();
        for &tag in tags.iter().filter(|&&tag| f.orig(tag) == b"@see") {
            if !has_text(f, tag, end) {
                let message = "Content missing for @see tag in member variable comment";
                report.add(tag, "EmptySees", message);
            }
        }
        let mut vars = tags.iter().filter(|&&tag| f.orig(tag) == b"@var");
        let Some(&var) = vars.next() else {
            let message = "Missing @var tag in member variable comment";
            report.add(end, "MissingVar", message);
            continue;
        };
        for &tag in vars {
            let message = "Only one @var tag is allowed in a member variable comment";
            report.add(tag, "DuplicateVar", message);
        }
        if tags[0] != var {
            let message = "The @var tag must be the first tag in a member variable comment";
            report.add(var, "VarOrder", message);
        }
        if !has_text(f, var, end) {
            let message = "Content missing for @var tag in member variable comment";
            report.add(var, "EmptyVar", message);
        }
    }
}
