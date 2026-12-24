use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_comments::clear_blank_lines;
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;
use crate::token::Kind;
use std::cell::Cell;

/// Puts spacing blank lines before a property (spacing_before_first before the
/// first one of a class), and none between it and its comment.
#[derive(Clone, Copy)]
pub struct MemberVarSpacingSniff {
    pub spacing: usize,
    pub spacing_before_first: usize,
}

impl Default for MemberVarSpacingSniff {
    fn default() -> Self {
        MemberVarSpacingSniff {
            spacing: 1,
            spacing_before_first: 1,
        }
    }
}

impl Fixer for MemberVarSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/MemberVarSpacingSniff.php")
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
        Some(Box::new(MemberVarSpacingSniff {
            spacing: lines("spacing", self.spacing),
            spacing_before_first: lines("spacingBeforeFirst", self.spacing_before_first),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let done = Cell::new(0);
            for i in 0..f.len() {
                if i >= done.get() && is_property(f, i) {
                    self.fix_spacing(f, i);
                    if f.bodies(i).filter(|&open| owns_class(f, open)).count() == 1 {
                        done.set(f.next(i, |j| f.is(j, b";")).unwrap_or(0));
                    }
                }
            }
        })
    }
}

fn owns_class(f: &PhpcsFile, open: usize) -> bool {
    f.brace_owner(open)
        .is_some_and(|owner| f.is_class_like(owner))
}

/// The variable at i is in a class, but not in one of its functions.
fn is_property(f: &PhpcsFile, i: usize) -> bool {
    if f.kind(i) != Kind::Variable {
        return false;
    }
    let mut owners = f.bodies(i).filter_map(|open| f.brace_owner(open));
    let owner = owners.find(|&owner| f.is_class_like(owner) || f.is_keyword(owner, b"function"));
    owner.is_some_and(|owner| f.is_class_like(owner)) && !is_parameter(f, i)
}

fn is_parameter(f: &PhpcsFile, i: usize) -> bool {
    let is_function = |open: usize| {
        let prev = f.prev_effective(open);
        if f.is_any_keyword(prev, &[b"use", b"function"]) {
            return true;
        }
        let is_name = |&name: &usize| matches!(f.kind(name), Kind::Ident | Kind::Keyword);
        let mut before = prev.filter(is_name).and_then(|name| f.prev_effective(name));
        if let Some(amp) = before.filter(|&j| f.is(j, b"&")) {
            before = f.prev_effective(amp);
        }
        f.is_keyword(before, b"function")
    };
    let mut parens = f.around(i).filter(|&open| f.is(open, b"("));
    parens.any(is_function)
}

impl MemberVarSpacingSniff {
    fn fix_spacing(&self, f: &PhpcsFixer, i: usize) {
        let Some(declaration) = start_of_declaration(f, i) else {
            return;
        };
        let mut start = declaration;
        let mut prev = f.prev_non_space(declaration);
        while let Some(open) = prev
            .filter(|&p| f.kind(p) == Kind::AttributeEnd)
            .and_then(|p| f.partner(p))
        {
            start = open;
            prev = f.prev_non_space(open);
        }
        if let Some(prev) = prev.filter(|&p| f.is_empty(p)) {
            let code = f.prev_effective(prev);
            if f.doc(prev) == Some(DocPart::Close)
                || code.is_none_or(|code| f.line(code) != f.line(prev))
            {
                start = prev;
            }
        }
        clear_blank_lines(f, start + 1, declaration);

        let first = if start == declaration {
            (f.first_on_line(start)..=start)
                .find(|&j| !f.is_empty(j))
                .unwrap_or(start)
        } else if f.doc(start) == Some(DocPart::Close) {
            f.doc_opener(start)
        } else {
            let code = f.prev_effective(start).map_or(0, |code| code + 1);
            let is_first = |j: usize| {
                matches!(
                    f.kind(j),
                    Kind::Comment | Kind::DocComment | Kind::AttributeStart
                )
            };
            f.next(code, is_first).unwrap_or(start)
        };
        let Some(prev) = f.prev_non_space(first) else {
            return;
        };
        let owner = f.scope_condition(prev).filter(|_| f.is(prev, b"}"));
        let follows_function =
            owner.is_some_and(|owner| f.is_keyword(owner, b"function") && !f.is_closure(owner));
        if follows_function {
            return;
        }
        let owner = f.scope_condition(prev).filter(|_| f.is(prev, b"{"));
        let spacing = if owner.is_some_and(|owner| f.is_class_like(owner)) {
            self.spacing_before_first
        } else {
            self.spacing
        };
        if f.line(first) == f.line(prev) + 1 + spacing {
            return;
        }
        f.changeset(|| {
            for j in (prev + 1..first).filter(|&j| f.line(j) != f.line(prev)) {
                if f.line(j) == f.line(first) {
                    if spacing > 0 {
                        f.prepend(j, &f.eol.repeat(spacing));
                    }
                    break;
                }
                f.clear(j);
            }
        });
    }
}

/// The first word of the declaration of the property at i.
fn start_of_declaration(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 && !f.is_any(j - 1, &[b";", b"{", b"}"]) {
        j -= 1;
        if f.is_any(j, &[b")", b"]"]) {
            j = f.partner(j).unwrap_or(j);
        }
    }
    let is_modifier = |&j: &usize| {
        f.is_any_keyword(
            j,
            &[
                b"public",
                b"protected",
                b"private",
                b"static",
                b"final",
                b"var",
                b"readonly",
                b"abstract",
                b"public(set)",
                b"protected(set)",
                b"private(set)",
            ],
        )
    };
    (j..i).find(is_modifier)
}
