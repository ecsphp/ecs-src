use std::path::Path;

use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{in_strings, inside_brackets, is_one_column};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, text};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space after a property type and orders the modifiers: final and
/// abstract, the visibility, the set-visibility, then static and readonly.
pub struct PropertyDeclaration;

impl Fixer for PropertyDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\PropertyDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Classes/PropertyDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while fix_one(s) {
            changed = true;
        }
        if changed {
            s.reload(&s.render());
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let is_declared = |&i: &usize| f.kind(i) == Kind::Variable && is_in_class(f, i);
        for i in (0..f.len()).filter(is_declared) {
            report_property(f, i, &mut report);
        }
        report.into_errors()
    }
}

/// The variable is neither in a function nor among its parameters.
fn is_in_class(f: &PhpcsFile, i: usize) -> bool {
    let scopes = f.scopes();
    let Some(&class) = scopes.conditions(i).last() else {
        return false;
    };
    let is_parameter = |open: usize| {
        let owner = scopes.paren_owner(open).map(|owner| scopes.codes[owner]);
        matches!(owner, Some("function" | "use"))
    };
    matches!(scopes.codes[class], "class" | "interface" | "trait") && !f.around(i).any(is_parameter)
}

fn report_property(f: &PhpcsFile, variable: usize, report: &mut Report) {
    let is_any_of = |i: usize, names: &[&[&[u8]]]| names.iter().any(|n| f.is_any_keyword(i, n));
    let name = text(f, variable);
    if name.starts_with("$_") {
        let message = format!(
            "Property name \"{name}\" should not be prefixed with an underscore to indicate visibility"
        );
        report.add(variable, "Underscore", message);
    }

    let before = f.prev(variable, |i| {
        f.kind(i) == Kind::Variable
            || f.is_any(i, &[b";", b"{"])
            || is_any_of(i, &[SCOPES, SET_SCOPES, OTHER_MODIFIERS])
    });
    // only the first of "$a, $b"
    if before.is_some_and(|i| f.kind(i) == Kind::Variable) {
        return;
    }
    if f.is_keyword(before, b"var") {
        let message = "The var keyword must not be used to declare a property";
        report.add(variable, "VarUsed", message);
    }
    let next = f.next(variable + 1, |i| {
        f.kind(i) == Kind::Variable || f.is(i, b";")
    });
    if next.is_some_and(|i| f.kind(i) == Kind::Variable) {
        let message = "There must not be more than one property declared per statement";
        report.add(variable, "Multiple", message);
    }

    let start = f.prev(variable, |i| {
        f.is_any(i, &[b";", b"{", b"}"]) || f.kind(i) == Kind::AttributeEnd
    });
    let start = start.map_or(0, |i| i + 1);
    let is_modifier =
        |i: usize| f.is_empty(i) || is_any_of(i, &[SCOPES, SET_SCOPES, OTHER_MODIFIERS]);
    let type_start = f.next(start, |i| !is_modifier(i)).unwrap_or(variable);
    let is_type = |i: usize| {
        f.kind(i) == Kind::Ident
            || f.is_any_keyword(i, &[b"array", b"callable"])
            || f.is_any(i, &[b"|", b"&", b"(", b")"])
    };
    if let Some(end) = (type_start..variable).rev().find(|&i| is_type(i))
        && f.is_space(end + 1)
        && f.content(end + 1) != b" "
        && let Some(comment) = f.next_non_space(end + 1).filter(|&i| f.is_empty(i))
    {
        let found = if f.line(comment) == f.line(end) {
            f.length(end + 1).to_string()
        } else {
            "newline".to_string()
        };
        let message =
            format!("There must be 1 space after the property type declaration; {found} found");
        report.add(end, "SpacingAfterType", message);
    }

    if !(start..type_start).any(|i| is_any_of(i, &[SCOPES, SET_SCOPES])) {
        let message = format!("Visibility must be declared on property \"{name}\"");
        report.add(variable, "ScopeMissing", message);
    }
}

const SCOPES: &[&[u8]] = &[b"public", b"protected", b"private"];
const SET_SCOPES: &[&[u8]] = &[b"public(set)", b"protected(set)", b"private(set)"];
const OTHER_MODIFIERS: &[&[u8]] = &[b"var", b"static", b"readonly", b"final", b"abstract"];

/// Makes one change, at the last property that needs one.
fn fix_one(s: &mut Stream) -> bool {
    if !s.tokens().iter().any(|t| t.kind == Kind::Variable) {
        return false;
    }
    let in_class = inside_brackets(s, |open, around| match s.at(open).value.as_slice() {
        b"{" => match s.brace_owner(open) {
            Some(owner) if s.is_any_keyword(Some(owner), &[b"function", b"enum"]) => false,
            Some(owner) if s.is_class_like(owner) => true,
            _ => around,
        },
        b"(" => around && !opens_parameters(s, open),
        _ => around,
    });
    if !in_class.contains(&true) {
        return false;
    }
    let in_string = in_strings(s);
    (0..s.len()).rev().any(|i| {
        in_class[i]
            && !in_string[i]
            && s.kind(i) == Kind::Variable
            && fix_property(s, &in_string, i)
    })
}

/// The "(" of a function's parameters or of a closure's use list.
fn opens_parameters(s: &Stream, open: usize) -> bool {
    let owner = s.prev_meaningful(open);
    if s.is_any_keyword(owner, &[b"function", b"use"]) {
        return true;
    }
    let Some(name) = owner.filter(|&o| s.kind(o) == Kind::Ident) else {
        return false;
    };
    let mut before = s.prev_meaningful(name);
    if let Some(reference) = before.filter(|&b| s.is_punct(Some(b), b"&")) {
        before = s.prev_meaningful(reference);
    }
    s.is_keyword(before, b"function")
}

fn fix_property(s: &mut Stream, in_string: &[bool], variable: usize) -> bool {
    let last = |matches: &dyn Fn(usize) -> bool| {
        (0..variable).rev().find(|&i| !in_string[i] && matches(i))
    };
    let keyword = |names: &[&[u8]]| last(&|i| s.is_any_keyword(Some(i), names));

    // only the first of "$a, $b"
    let before = last(&|i| {
        s.kind(i) == Kind::Variable
            || s.is_any_punct(Some(i), &[b";", b"{"])
            || [SCOPES, SET_SCOPES, OTHER_MODIFIERS]
                .iter()
                .any(|names| s.is_any_keyword(Some(i), names))
    });
    if before.is_some_and(|b| s.kind(b) == Kind::Variable) {
        return false;
    }

    let start =
        last(&|i| s.is_any_punct(Some(i), &[b";", b"{", b"}"]) || s.kind(i) == Kind::AttributeEnd)
            .map_or(0, |i| i + 1);
    let is_modifier = |i: &usize| {
        s.at(*i).is_trivia()
            || [SCOPES, SET_SCOPES, OTHER_MODIFIERS]
                .iter()
                .any(|names| s.is_any_keyword(Some(*i), names))
    };
    let type_start = (start..variable)
        .find(|i| !is_modifier(i))
        .unwrap_or(variable);
    if let Some(end) = type_end(s, in_string, type_start, variable) {
        if s.kind(end + 1) != Kind::Whitespace {
            s.insert_at(end + 1, space());
            return true;
        }
        if !is_one_column(s, end + 1) && s.next_non_whitespace(end) == s.next_meaningful(end) {
            s.set_value(end + 1, b" ");
            return true;
        }
    }

    let declared = |names: &[&[u8]]| {
        (start..type_start)
            .any(|i| s.is_any_keyword(Some(i), names))
            .then(|| keyword(names))
            .flatten()
    };
    let (scope, set_scope) = (declared(SCOPES), declared(SET_SCOPES));
    if let (Some(scope), Some(set_scope)) = (scope, set_scope)
        && scope > set_scope
    {
        move_before(s, scope, set_scope);
        return true;
    }
    let Some(first) = scope.or(set_scope) else {
        return false;
    };
    let last_scope = set_scope.unwrap_or(first);
    for name in [&b"final"[..], b"abstract"] {
        if let Some(modifier) = declared(&[name]).filter(|&m| m > first) {
            move_before(s, modifier, first);
            return true;
        }
    }
    for name in [&b"static"[..], b"readonly"] {
        if let Some(modifier) = declared(&[name]).filter(|&m| m < last_scope) {
            move_after(s, modifier, last_scope);
            return true;
        }
    }
    false
}

/// The last token of the type between start and the variable.
fn type_end(s: &Stream, in_string: &[bool], start: usize, variable: usize) -> Option<usize> {
    let mut end = None;
    let mut i = start;
    while i < variable && (s.kind(i) != Kind::Variable || in_string[i]) {
        if s.is_punct(Some(i), b"(") && s.is_cast_paren(i) {
            i = s.match_forward(i)?;
        } else if !in_string[i]
            && (s.kind(i) == Kind::Ident
                || s.is_any_keyword(Some(i), &[b"array", b"callable"])
                || s.is_any_punct(Some(i), &[b"|", b"&", b"(", b")"]))
        {
            end = Some(i);
        }
        i += 1;
    }
    end
}

/// Takes the modifier at i out, with the whitespace after it.
fn take(s: &mut Stream, i: usize) {
    s.remove_at(i);
    while i < s.len() && s.kind(i) == Kind::Whitespace {
        s.remove_at(i);
    }
}

fn move_before(s: &mut Stream, modifier: usize, to: usize) {
    let token = s.at(modifier).clone();
    take(s, modifier);
    s.insert_slice_at(to, vec![token, space()]);
}

fn move_after(s: &mut Stream, modifier: usize, to: usize) {
    let token = s.at(modifier).clone();
    s.insert_slice_at(to + 1, vec![space(), token]);
    take(s, modifier);
}
