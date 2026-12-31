use std::collections::HashSet;
use std::ops::Range;

use crate::fixer::Fixer;
use crate::json::Value;
use crate::lexer::lex;
use crate::phpcs_file::{PhpcsFile, find, ltrim};
use crate::phpcs_parameters::parameters;
use crate::phpcs_report::{
    Report, ReportOnly, declaration_name, is_function, is_magic_method, is_unnamed_class,
    magic_name, text,
};
use crate::token::Kind;

/// Reports parameters that the body of the function does not use.
#[derive(Default)]
pub struct UnusedFunctionParameterSniff {
    /// Parameters with these types can be unused.
    pub ignored_types: Vec<String>,
}

impl ReportOnly for UnusedFunctionParameterSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnusedFunctionParameterSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let types = options.get("ignoreTypeHints")?.as_strings()?;
        Some(Box::new(Self {
            ignored_types: types.into_iter().map(String::from).collect(),
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| matches!(f.scopes().codes[i], "function" | "fn")) {
            check_function(f, report, i, &self.ignored_types);
        }
    }
}

fn check_function(f: &PhpcsFile, report: &mut Report, i: usize, ignored_types: &[String]) {
    let scope = f.scopes().scopes[i];
    let (Some(open), Some(close), Some(paren)) = (scope.opener, scope.closer, paren(f, i)) else {
        return;
    };
    let class = class_of_method(f, i);
    let implements = class.is_some_and(|class| has_parent(f, class, b"implements"));
    if class.is_some() && declaration_name(f, i).is_some_and(|name| has_fixed_parameters(&name)) {
        return;
    }
    let code = match class {
        Some(class) if has_parent(f, class, b"extends") => "FoundInExtendedClass",
        _ if implements => "FoundInImplementedInterface",
        _ => "Found",
    };
    let params = parameters(f, paren);
    let end = if f.is_keyword(i, b"fn") {
        close + 1
    } else {
        close
    };
    let Some(first) = f.next_effective(open + 1).filter(|&first| first < end) else {
        return;
    };
    if implements && is_stub(f, first) {
        return;
    }
    let used = used_variables(f, first..end.min(f.len()));
    let is_promoted = |name: &[u8]| {
        let mut same = params.iter().filter(|param| f.orig(param.name) == name);
        same.all(|param| param.is_promoted)
    };
    let mut errors = Vec::new();
    let mut is_before_used = false;
    for param in params.iter().rev() {
        let name = f.orig(param.name);
        if used.contains(name) || is_promoted(name) {
            is_before_used = true;
            continue;
        }
        let suffix = match is_before_used {
            _ if params.len() == 1 => "",
            true => "BeforeLastUsed",
            false => "AfterLastUsed",
        };
        if ignored_types.contains(&param.type_hint) {
            continue;
        }
        errors.push((format!("{code}{suffix}"), text(f, param.name)));
    }
    for (code, name) in errors.iter().rev() {
        let message = format!("The method parameter {name} is never used");
        report.add(i, code, message);
    }
}

fn paren(f: &PhpcsFile, i: usize) -> Option<usize> {
    if let Some(close) = f.scopes().paren_closer(i) {
        return f.partner(close);
    }
    let mut next = f.next_effective(i + 1)?;
    if f.is(next, b"&") {
        next = f.next_effective(next + 1)?;
    }
    f.closer(next).filter(|_| f.is(next, b"("))?;
    f.is_keyword(i, b"fn").then_some(next)
}

/// The class with a name around the method at i.
fn class_of_method(f: &PhpcsFile, i: usize) -> Option<usize> {
    let is_class =
        |&class: &usize| f.scopes().codes[class] == "class" && !is_unnamed_class(f, class);
    let mut conditions = f.scopes().conditions(i).into_iter();
    conditions.find(is_class).filter(|_| is_function(f, i))
}

/// The class "extends" or "implements" something.
fn has_parent(f: &PhpcsFile, class: usize, keyword: &[u8]) -> bool {
    let open = f.scopes().scopes[class].opener.unwrap_or(class);
    let at = (class + 1..open).find(|&i| f.is_keyword(i, keyword));
    let name = at.and_then(|at| f.next_non_space(at + 1));
    name.is_some_and(|name| f.kind(name) == Kind::Ident)
}

/// The parameters of most magic methods are up to PHP.
fn has_fixed_parameters(name: &str) -> bool {
    let magic = magic_name(name);
    magic.is_some_and(|name| {
        is_magic_method(&name) && !matches!(name.as_str(), "construct" | "invoke")
    })
}

/// The body only throws, or returns one token.
fn is_stub(f: &PhpcsFile, first: usize) -> bool {
    if f.is_keyword(first, b"throw") {
        return true;
    }
    let Some(value) = f.next_effective(first + 1) else {
        return false;
    };
    f.is_keyword(first, b"return") && (f.is(value, b";") || f.is(f.next_effective(value + 1), b";"))
}

/// The variables in the body, also those in strings and "${name}".
fn used_variables(f: &PhpcsFile, body: Range<usize>) -> HashSet<Vec<u8>> {
    let mut used = HashSet::new();
    let mut i = body.start;
    while i < body.end {
        let is_text =
            |i: usize| f.kind(i) == Kind::String && (f.toks[i].interpolated || f.toks[i].heredoc);
        if f.kind(i) == Kind::Variable && f.orig(i) == b"$" {
            let brace = f.next_non_space(i + 1).filter(|&open| f.is(open, b"{"));
            let name = brace.and_then(|open| f.next_non_space(open + 1));
            if let Some(name) = name.filter(|&name| f.kind(name) == Kind::Ident) {
                used.insert([b"$", f.orig(name)].concat());
            }
        } else if f.kind(i) == Kind::Variable {
            used.insert(f.orig(i).to_vec());
        } else if is_text(i) {
            let end = (i..body.end).find(|&j| !is_text(j)).unwrap_or(body.end);
            let content: Vec<&[u8]> = (i..end).map(|j| f.orig(j)).collect();
            used.extend(string_variables(&content.concat()));
            i = end;
            continue;
        } else if f.kind(i) == Kind::String && f.orig(i).starts_with(b"\"") {
            used.extend(string_variables(f.orig(i)));
        }
        i += 1;
    }
    used
}

fn string_variables(v: &[u8]) -> Vec<Vec<u8>> {
    let label = ltrim(v.strip_prefix(b"<<<").unwrap_or(v));
    if label.starts_with(b"'") {
        return Vec::new();
    }
    let tokens = lex(&[b"<?php ", v, b";"].concat());
    let variables = tokens.into_iter().filter(|t| t.kind == Kind::Variable);
    let mut found: Vec<Vec<u8>> = variables.map(|t| t.value.into()).collect();
    let mut from = 0;
    while let Some(at) = find(&v[from..], b"${").map(|at| from + at) {
        let slashes = v[..at].iter().rev().take_while(|&&c| c == b'\\').count();
        let is_part = |c: &&u8| c.is_ascii_alphanumeric() || **c == b'_' || **c >= 0x80;
        let len = v[at + 2..].iter().take_while(is_part).count();
        if slashes % 2 == 0 && len > 0 {
            found.push([b"$", &v[at + 2..at + 2 + len]].concat());
        }
        from = at + 2;
    }
    found
}
