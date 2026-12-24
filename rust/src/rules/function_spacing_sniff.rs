use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts spacing blank lines before and after a function, spacing_before_first
/// and spacing_after_last at the edges of its scope.
#[derive(Clone, Copy)]
pub struct FunctionSpacingSniff {
    pub spacing: usize,
    pub spacing_before_first: usize,
    pub spacing_after_last: usize,
}

impl Default for FunctionSpacingSniff {
    fn default() -> Self {
        FunctionSpacingSniff {
            spacing: 2,
            spacing_before_first: 2,
            spacing_after_last: 2,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let lines = |key: &str, default: usize| match options.get(key) {
            Some(Value::Number(n)) => n.parse::<f64>().map_or(default, |n| n.max(0.0) as usize),
            _ => default,
        };
        Some(Box::new(FunctionSpacingSniff {
            spacing: lines("spacing", self.spacing),
            spacing_before_first: lines("spacingBeforeFirst", self.spacing_before_first),
            spacing_after_last: lines("spacingAfterLast", self.spacing_after_last),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(
            s,
            |f, i| f.is_named_function(i),
            |f, i| self.fix_spacing(f, i),
        )
    }
}

fn is_ignored(f: &PhpcsFile, i: usize) -> bool {
    let modifiers: [&[u8]; 6] = [
        b"public",
        b"protected",
        b"private",
        b"static",
        b"abstract",
        b"final",
    ];
    f.is_space(i) || f.is_any_keyword(i, &modifiers)
}

impl FunctionSpacingSniff {
    fn fix_spacing(&self, f: &PhpcsFixer, function: usize) {
        let prev = f.prev_effective(function);
        if prev.is_some_and(|p| f.kind(p) == Kind::OpenTag && f.line(p) != 1) {
            return;
        }
        let end = f
            .scope_closer(function)
            .or_else(|| f.next(function, |i| f.is(i, b";")));
        self.fix_space_after(f, end.unwrap_or(0));
        self.fix_space_before(f, function);
    }

    fn fix_space_after(&self, f: &PhpcsFixer, end: usize) {
        let next_code = |from: usize| (from..f.len()).find(|&i| !is_ignored(f, i)).unwrap_or(0);
        let mut after = next_code(end + 1);
        if f.is_empty(after) && f.line(after) == f.line(end) {
            after = next_code(after + 1);
        }
        let required = if f.is(after, b"}") {
            self.spacing_after_last
        } else {
            self.spacing
        };
        let is_next = |i: usize| f.doc(i) == Some(DocPart::Open) || f.line(i) != f.line(end);
        let Some(next_line) = f.next(end + 1, is_next).filter(|&i| i + 1 != f.len()) else {
            return;
        };
        let Some(next) = f.next_non_space(next_line) else {
            return;
        };
        if f.line(next) - f.line(next_line) == required {
            return;
        }
        f.changeset(|| {
            for i in next_line..=next {
                if f.line(i) == f.line(next) {
                    f.prepend(i, &f.eol.repeat(required));
                    break;
                }
                f.clear(i);
            }
        });
    }

    fn fix_space_before(&self, f: &PhpcsFixer, function: usize) {
        let before = f.prev(function, |i| !is_ignored(f, i));
        let declaration = f.next_non_space(before.map_or(0, |i| i + 1)).unwrap_or(0);
        let declaration = f.first_on_line(declaration);
        let before = last_before(f, declaration);
        let required = if f.is(before, b"{") {
            self.spacing_before_first
        } else {
            self.spacing
        };

        let first = f.next_non_space(before + 1).unwrap_or(0);
        let Some(prev_line) = f.prev(first, |i| f.line(i) != f.line(first)) else {
            if declaration > 0 {
                f.append(0, &f.eol.repeat(required));
            }
            return;
        };
        let last = f.prev_non_space(declaration).unwrap_or(0);
        if f.kind(last) == Kind::Comment || follows_function(f, before, prev_line) {
            return;
        }
        let found = f.line(first).saturating_sub(f.line(before) + 1);
        if found < required {
            f.append(prev_line, &f.eol.repeat(required - found));
        } else if found > required {
            let space = (before + 1..function).find(|&i| f.is_space(i));
            let space = space.unwrap_or(function - 1);
            let next = f.next_non_space(space + 1).unwrap_or(0);
            f.changeset(|| {
                for i in (space..next).filter(|&i| f.line(i) != f.line(before)) {
                    if f.line(i) == f.line(next) {
                        f.prepend(i, &f.eol.repeat(required));
                        break;
                    }
                    f.clear(i);
                }
            });
        }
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
