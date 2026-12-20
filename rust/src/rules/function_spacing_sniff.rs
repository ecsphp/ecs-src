use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts two blank lines before and after a function.
pub struct FunctionSpacingSniff;

impl Fixer for FunctionSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/FunctionSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| f.is_named_function(i), fix_spacing)
    }
}

const SPACING: usize = 2;

fn fix_spacing(f: &PhpcsFixer, function: usize) {
    let prev = f.prev_effective(function);
    if prev.is_some_and(|p| f.kind(p) == Kind::OpenTag && f.line(p) != 1) {
        return;
    }
    let end = f
        .scope_closer(function)
        .or_else(|| f.next(function, |i| f.is(i, b";")));
    fix_space_after(f, end.unwrap_or(0));
    fix_space_before(f, function);
}

fn fix_space_after(f: &PhpcsFixer, end: usize) {
    let is_next = |i: usize| f.doc(i) == Some(DocPart::Open) || f.line(i) != f.line(end);
    let Some(next_line) = f.next(end + 1, is_next).filter(|&i| i + 1 != f.len()) else {
        return;
    };
    let Some(next) = f.next_non_space(next_line) else {
        return;
    };
    if f.line(next) - f.line(next_line) == SPACING {
        return;
    }
    f.changeset(|| {
        for i in next_line..=next {
            if f.line(i) == f.line(next) {
                f.prepend(i, &f.eol.repeat(SPACING));
                break;
            }
            f.clear(i);
        }
    });
}

fn fix_space_before(f: &PhpcsFixer, function: usize) {
    let is_modifier = |i: usize| {
        f.is_any_keyword(
            i,
            &[
                b"public",
                b"protected",
                b"private",
                b"static",
                b"abstract",
                b"final",
            ],
        )
    };
    let before = f.prev(function, |i| !f.is_space(i) && !is_modifier(i));
    let declaration = f.next_non_space(before.map_or(0, |i| i + 1)).unwrap_or(0);
    let declaration = f.first_on_line(declaration);
    let before = last_before(f, declaration);

    let first = f.next_non_space(before + 1).unwrap_or(0);
    let Some(prev_line) = f.prev(first, |i| f.line(i) != f.line(first)) else {
        if declaration > 0 {
            f.append(0, &f.eol.repeat(SPACING));
        }
        return;
    };
    let last = f.prev_non_space(declaration).unwrap_or(0);
    if f.kind(last) == Kind::Comment || follows_function(f, before, prev_line) {
        return;
    }
    let found = f.line(first).saturating_sub(f.line(before) + 1);
    if found < SPACING {
        f.append(prev_line, &f.eol.repeat(SPACING - found));
    } else if found > SPACING {
        let space = (before + 1..function).find(|&i| f.is_space(i));
        let space = space.unwrap_or(function - 1);
        let next = f.next_non_space(space + 1).unwrap_or(0);
        f.changeset(|| {
            for i in (space..next).filter(|&i| f.line(i) != f.line(before)) {
                if f.line(i) == f.line(next) {
                    f.prepend(i, &f.eol.repeat(SPACING));
                    break;
                }
                f.clear(i);
            }
        });
    }
}

/// The last token before the doc comment and the attributes of the declaration.
fn last_before(f: &PhpcsFile, declaration: usize) -> usize {
    let mut seen_doc = false;
    let mut i = declaration;
    while i > 1 {
        i -= 1;
        if f.doc(i) == Some(DocPart::Close) && !seen_doc {
            i = f.doc_opener(i);
            seen_doc = true;
        } else if f.kind(i) == Kind::AttributeEnd {
            i = f.partner(i).unwrap_or(i);
        } else if !f.is_space(i) {
            return i;
        }
    }
    0
}

/// Another function ends or starts on the line before, it has the space then.
fn follows_function(f: &PhpcsFile, before: usize, prev_line: usize) -> bool {
    let owners = f.bodies(prev_line).find_map(|open| f.scope_condition(open));
    for i in (owners.unwrap_or(0) + 1..=before).rev() {
        if f.is(i, b"}") {
            let owner = f.scope_condition(i);
            return owner.is_some_and(|owner| f.is_named_function(owner));
        }
        if f.is_named_function(i) {
            return true;
        }
        if f.line(i) + 1 == f.line(before) {
            return false;
        }
    }
    false
}
