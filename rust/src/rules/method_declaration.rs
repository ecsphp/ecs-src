use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::inside_brackets;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Place, Report, declaration_name, is_function, place};
use crate::stream::Stream;
use crate::token::Kind;

/// Orders method modifiers: abstract and final before the visibility, static
/// after it: "public final static function" -> "final public static function".
pub struct MethodDeclaration;

impl Fixer for MethodDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\MethodDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Methods/MethodDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while fix_all(s) {
            s.reload(&s.render());
            changed = true;
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Some(name) = declaration_name(f, i) else {
                continue;
            };
            let is_prefixed = name.starts_with('_') && name.len() > 1 && !name.starts_with("__");
            if is_prefixed && matches!(place(f, i), Place::Class(_)) {
                let message = format!(
                    "Method name \"{name}\" should not be prefixed with an underscore to indicate visibility"
                );
                report.add(i, "Underscore", message);
            }
        }
        report.into_errors()
    }
}

const VISIBILITY: &[&[u8]] = &[b"public", b"protected", b"private"];
const OTHERS: &[&[u8]] = &[b"abstract", b"static", b"final"];

fn fix_all(s: &mut Stream) -> bool {
    let wrong: Vec<Modifiers> = (0..s.len())
        .filter(|&i| s.is_keyword(Some(i), b"function") && has_name(s, i))
        .map(|i| modifiers(s, i))
        .filter(Modifiers::is_wrong)
        .collect();
    if wrong.is_empty() {
        return false;
    }
    let in_class = inside_brackets(s, |open, around| {
        if !s.is_punct(Some(open), b"{") || is_dynamic_name(s, open) {
            return around;
        }
        s.brace_owner(open)
            .is_some_and(|owner| s.is_class_like(owner))
    });
    let mut changed = false;
    for found in wrong.iter().filter(|found| in_class[found.function]) {
        reorder(s, found);
        changed = true;
    }
    changed
}

/// "$o->{...}" or "${...}"
fn is_dynamic_name(s: &Stream, brace: usize) -> bool {
    s.prev_meaningful(brace).is_some_and(|p| {
        s.kind(p) == Kind::Variable || s.is_any_punct(Some(p), &[b"->", b"?->", b"::", b"$"])
    })
}

fn has_name(s: &Stream, function: usize) -> bool {
    let mut name = s.next_meaningful(function);
    if let Some(reference) = name.filter(|&n| s.is_punct(Some(n), b"&")) {
        name = s.next_meaningful(reference);
    }
    name.is_some_and(|n| s.kind(n) != Kind::Punct)
}

/// The first modifier of each kind.
struct Modifiers {
    function: usize,
    visibility: Option<usize>,
    is_static: Option<usize>,
    is_abstract: Option<usize>,
    is_final: Option<usize>,
}

impl Modifiers {
    fn is_wrong(&self) -> bool {
        self.visibility.is_some()
            && (self.is_final > self.visibility
                || self.is_abstract > self.visibility
                || self.is_static.is_some() && self.is_static < self.visibility)
    }
}

fn modifiers(s: &Stream, function: usize) -> Modifiers {
    let start = (0..function)
        .rev()
        .take_while(|&i| {
            s.at(i).is_trivia()
                || s.is_any_keyword(Some(i), VISIBILITY)
                || s.is_any_keyword(Some(i), OTHERS)
        })
        .last()
        .unwrap_or(function);
    let first = |names: &[&[u8]]| (start..function).find(|&i| s.is_any_keyword(Some(i), names));
    Modifiers {
        function,
        visibility: first(VISIBILITY),
        is_static: first(&[b"static"]),
        is_abstract: first(&[b"abstract"]),
        is_final: first(&[b"final"]),
    }
}

/// Only changes values, so that other indexes stay right.
fn reorder(s: &mut Stream, found: &Modifiers) {
    let Some(visibility) = found.visibility else {
        return;
    };
    let mut words = s.at(visibility).value.to_vec();
    for (modifier, word) in [
        (found.is_final, &b"final "[..]),
        (found.is_abstract, b"abstract "),
    ] {
        if let Some(modifier) = modifier.filter(|&m| m > visibility) {
            clear_modifier(s, modifier);
            words = [word, &words].concat();
        }
    }
    if let Some(modifier) = found.is_static.filter(|&m| m < visibility) {
        clear_modifier(s, modifier);
        words.extend_from_slice(b" static");
    }
    s.set_value(visibility, words);
}

/// Clears the modifier at i and the rest of its line up to the next code, like
/// blink, but not a docblock or a comment that goes on in the next line.
fn clear_modifier(s: &mut Stream, i: usize) {
    s.set_value(i, b"");
    let mut next = i + 1;
    if s.at(next).is_comment() {
        let v = &s.at(next).value;
        if v.starts_with(b"/**") || v.contains(&b'\n') {
            return;
        }
        let is_line_comment = s.at(next).is_line_comment();
        s.set_value(next, b"");
        if !is_line_comment {
            return;
        }
        next += 1;
    }
    if s.kind(next) == Kind::Whitespace {
        let v = &s.at(next).value;
        let rest = v
            .iter()
            .position(|&c| c == b'\n')
            .map_or(v.len(), |n| n + 1);
        let rest = v[rest..].to_vec();
        s.set_value(next, rest);
    }
}
