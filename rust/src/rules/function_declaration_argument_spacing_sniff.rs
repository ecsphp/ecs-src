use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_functions::Function;
use crate::phpcs_report::{CodingError, Report, text};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

/// One space after a type, a modifier and a comma in a list of parameters, none
/// around "=" and inside of the parentheses.
#[derive(Clone, Copy, Default)]
pub struct FunctionDeclarationArgumentSpacingSniff {
    pub equals_spacing: usize,
    pub required_spaces_after_open: usize,
    pub required_spaces_before_close: usize,
}

impl Fixer for FunctionDeclarationArgumentSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationArgumentSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Functions/FunctionDeclarationArgumentSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            equals_spacing: size(options, "equalsSpacing", self.equals_spacing),
            required_spaces_after_open: size(
                options,
                "requiredSpacesAfterOpen",
                self.required_spaces_after_open,
            ),
            required_spaces_before_close: size(
                options,
                "requiredSpacesBeforeClose",
                self.required_spaces_before_close,
            ),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for open in (0..f.len()).flat_map(|i| parameter_lists(f, i)) {
                space_parameters(f, open, self);
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for open in (0..f.len()).flat_map(|i| parameter_lists(f, i)) {
            let Some(close) = f.closer(open) else {
                continue;
            };
            for parameter in parameters(f, open, close) {
                let Some((equals, value)) = parameter.default else {
                    continue;
                };
                let name = text(f, parameter.variable);
                let wanted = self.equals_spacing;
                let parts = [
                    (parameter.variable, equals, "SpaceBeforeEquals"),
                    (equals, value, "SpaceAfterEquals"),
                ];
                for (from, to, code) in parts {
                    if (from + 1..to).all(|i| f.is_space(i)) {
                        continue;
                    }
                    let found = if f.line(from) != f.line(to) {
                        "newline".to_string()
                    } else {
                        space_behind(f, from).to_string()
                    };
                    if found == wanted.to_string() {
                        continue;
                    }
                    let place = if code == "SpaceBeforeEquals" {
                        format!("argument \"{name}\" and equals sign")
                    } else {
                        format!("default value and equals sign for argument \"{name}\"")
                    };
                    let message = format!(
                        "Incorrect spacing between {place}; expected {wanted} but found {found}"
                    );
                    report.add(equals, code, message);
                }
            }
        }
        report.into_errors()
    }
}

#[derive(Default)]
struct Parameter {
    variable: usize,
    /// The "=" and the first token of the value.
    default: Option<(usize, usize)>,
    /// The "&" and "...".
    prefixes: [Option<usize>; 2],
    type_end: Option<usize>,
    has_type: bool,
    modifiers: [Option<usize>; 3],
    comma: Option<usize>,
}

/// The "(" of the parameters and captures of the function at i.
fn parameter_lists(f: &PhpcsFile, i: usize) -> Vec<usize> {
    if f.is_member_access(f.prev_effective(i)) {
        return Vec::new();
    }
    let Some(function) = Function::at(f, i) else {
        return arrow_function_parens(f, i).into_iter().collect();
    };
    let captures = function.capture_parens(f).map(|parens| parens.0);
    [Some(function.open), captures]
        .into_iter()
        .flatten()
        .collect()
}

fn space_behind(f: &PhpcsFile, i: usize) -> usize {
    if f.is_space(i + 1) {
        f.length(i + 1)
    } else {
        0
    }
}

fn arrow_function_parens(f: &PhpcsFile, i: usize) -> Option<usize> {
    if !f.is_keyword(i, b"fn") || f.is_keyword(f.prev_effective(i), b"function") {
        return None;
    }
    let mut open = f.next_effective(i + 1)?;
    if f.is(open, b"&") {
        open = f.next_effective(open + 1)?;
    }
    f.closer(open).filter(|_| f.is(open, b"(")).map(|_| open)
}

fn space_parameters(f: &PhpcsFixer, open: usize, rule: &FunctionDeclarationArgumentSpacingSniff) {
    let Some(close) = f.closer(open) else {
        return;
    };
    let spans_lines = f.line(open) != f.line(close);
    let parameters = parameters(f, open, close);
    if parameters.is_empty() && f.next_non_space(open + 1) == Some(close) {
        if close - open != 1 {
            f.changeset(|| clear_space_after(f, open));
        }
        return;
    }
    for (n, parameter) in parameters.iter().enumerate() {
        space_parameter(f, parameter, rule.equals_spacing);
        if n > 0
            && let Some(comma) = parameters[n - 1].comma
        {
            space_comma(f, comma, close, spans_lines);
        }
    }
    if spans_lines {
        return;
    }
    let found = |i: usize| if f.is_space(i) { f.length(i) } else { 0 };
    let wanted = rule.required_spaces_before_close;
    if found(close - 1) != wanted {
        if found(close - 1) == 0 {
            f.prepend(close, &spaces(wanted));
        } else {
            f.replace(close - 1, spaces(wanted));
        }
    }
    let wanted = rule.required_spaces_after_open;
    if found(open + 1) != wanted {
        if found(open + 1) == 0 {
            f.append(open, &spaces(wanted));
        } else {
            f.replace(open + 1, spaces(wanted));
        }
    }
}

fn clear_space_after(f: &PhpcsFixer, i: usize) {
    for j in (i + 1..f.len()).take_while(|&j| f.is_space(j)) {
        f.clear(j);
    }
}

fn space_parameter(f: &PhpcsFixer, parameter: &Parameter, equals_spacing: usize) {
    for prefix in parameter.prefixes.into_iter().flatten() {
        if f.is_space(prefix + 1) {
            f.changeset(|| clear_space_after(f, prefix));
        }
    }
    if let Some((equals, value)) = parameter.default {
        for (from, to) in [(parameter.variable, equals), (equals, value)] {
            let found = space_behind(f, from);
            let is_fine = f.line(from) == f.line(to) && found == equals_spacing;
            if from + 1 == to && equals_spacing == 0 || is_fine {
                continue;
            }
            if (from + 1..to).all(|i| f.is_space(i)) {
                f.changeset(|| {
                    if equals_spacing > 0 {
                        f.append(from, &spaces(equals_spacing));
                    }
                    clear_space_after(f, from);
                });
            }
        }
    }
    if let Some(end) = parameter.type_end.filter(|_| parameter.has_type) {
        let next = f.next_non_space(end + 1).unwrap_or(end + 1);
        let gap: Vec<u8> = (end + 1..next)
            .flat_map(|i| f.content(i).to_vec())
            .collect();
        if gap != b" " {
            one_space_after(f, end);
        }
    }
    for modifier in parameter.modifiers.into_iter().flatten() {
        let next = (modifier + 1..parameter.variable).find(|&i| !f.is_space(i));
        let breaks = next.is_some_and(|next| f.line(next) != f.line(modifier));
        if breaks || !f.is_space(modifier + 1) || f.length(modifier + 1) != 1 {
            one_space_after(f, modifier);
        }
    }
}

fn one_space_after(f: &PhpcsFixer, i: usize) {
    f.changeset(|| {
        f.append(i, b" ");
        clear_space_after(f, i);
    });
}

fn space_comma(f: &PhpcsFixer, comma: usize, close: usize, spans_lines: bool) {
    let prev = f.prev_effective(comma).unwrap_or(0);
    let breaks = f.line(prev) != f.line(comma);
    if breaks || (f.is_space(comma - 1) && f.length(comma - 1) != 0) {
        let next = f.next_effective(comma + 1).unwrap_or(close);
        f.changeset(|| {
            f.append(prev, b",");
            f.clear(comma);
            if f.line(comma) == f.line(next) {
                clear_space_after(f, comma);
                return;
            }
            for i in (0..comma).rev() {
                if !f.is_space(i) || f.line(i) == f.line(prev) {
                    break;
                }
                f.clear(i);
            }
            for i in comma + 1..f.len() {
                if !f.is_space(i) || f.line(i) != f.line(comma) {
                    break;
                }
                f.clear(i);
            }
        });
    }
    if spans_lines {
        let next = f.next_effective(comma + 1).filter(|&next| next < close);
        if f.line(next.unwrap_or(0)) != f.line(comma) {
            return;
        }
    }
    if !f.is_space(comma + 1) || f.length(comma + 1) == 0 {
        f.append(comma, b" ");
    } else if f.length(comma + 1) != 1 {
        f.replace(comma + 1, b" ");
    }
}

/// File::getMethodParameters.
fn parameters(f: &PhpcsFile, open: usize, close: usize) -> Vec<Parameter> {
    let mut out = Vec::new();
    let mut current = Parameter::default();
    let mut variable = None;
    let mut equals = None;
    let mut i = open;
    while i < close {
        i += 1;
        let is_end = i == close || f.is(i, b",");
        if is_end {
            if let Some(variable) = variable.take() {
                let value = equals.and_then(|equals| f.next_effective(equals + 1));
                current.variable = variable;
                current.default = equals.zip(value);
                current.comma = Some(i).filter(|&i| i != close);
                out.push(std::mem::take(&mut current));
                equals = None;
            }
            continue;
        }
        if f.is_any(i, &[b"(", b")"]) {
            if equals.is_none() && is_type_paren(f, i, open) {
                current.has_type = true;
                current.type_end = Some(i);
            } else {
                i = f.closer(i).unwrap_or(i);
            }
            continue;
        }
        if f.is_any(i, &[b"[", b"{"]) || f.kind(i) == Kind::AttributeStart {
            i = f.closer(i).unwrap_or(i);
            continue;
        }
        if f.kind(i) == Kind::Variable {
            variable = Some(i);
            continue;
        }
        if f.is(i, b"...") {
            current.prefixes[1] = Some(i);
            continue;
        }
        if f.is(i, b"=") {
            equals = Some(i);
            continue;
        }
        if equals.is_some() || f.is_argument_name(i) {
            continue;
        }
        let next = f.next_effective(i + 1);
        if f.is(i, b"&")
            && (next.is_some_and(|next| f.kind(next) == Kind::Variable) || f.is(next, b"..."))
        {
            current.prefixes[0] = Some(i);
        } else if f.is_any_keyword(i, &[b"public", b"protected", b"private"]) {
            current.modifiers[0] = Some(i);
        } else if f.is_any_keyword(i, &[b"public(set)", b"protected(set)", b"private(set)"]) {
            current.modifiers[1] = Some(i);
        } else if f.is_keyword(i, b"readonly") {
            current.modifiers[2] = Some(i);
        } else if f.is(i, b"?") {
            current.type_end = Some(i);
        } else if f.kind(i) == Kind::Ident
            || f.is_any(i, &[b"&", b"|", b"\\"])
            || f.is_any_keyword(i, &[b"callable", b"static", b"namespace"])
            || (f.is_keyword(i, b"array") && !f.is(next, b"("))
        {
            current.has_type = true;
            current.type_end = Some(i);
        }
    }
    out
}

/// The parenthesis at i groups types.
fn is_type_paren(f: &PhpcsFile, i: usize, open: usize) -> bool {
    let start = if f.is(i, b")") { f.partner(i) } else { Some(i) };
    let Some(prev) = start.and_then(|start| f.prev_effective(start)) else {
        return false;
    };
    prev == open
        || f.is_any(prev, &[b",", b"|"])
        || f.kind(prev) == Kind::AttributeEnd
        || f.is_any_keyword(
            prev,
            &[
                b"public",
                b"protected",
                b"private",
                b"readonly",
                b"final",
                b"public(set)",
                b"protected(set)",
                b"private(set)",
            ],
        )
}
