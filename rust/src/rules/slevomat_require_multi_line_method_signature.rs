use std::cell::Cell;

use super::slevomat_require_single_line_method_signature::{
    InvalidPattern, MethodPatterns, fix_unless_aborted,
};
use crate::array_items::{parameters, top_level};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{TAB_WIDTH, expand_tabs, line_end, spaces_to_tabs};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

const MIN_LINE_LENGTH: i64 = 121;

/// Gives each parameter of a method signature over 120 characters its own line.
pub struct RequireMultiLineMethodSignature;

/// When to split a signature: at a length or a count of parameters, not both.
struct Options {
    min_line_length: Option<i64>,
    min_parameters_count: Option<i64>,
    with_promoted_properties: bool,
    with_parameters_with_attributes: bool,
    patterns: MethodPatterns,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            min_line_length: Some(MIN_LINE_LENGTH),
            min_parameters_count: None,
            with_promoted_properties: false,
            with_parameters_with_attributes: false,
            patterns: MethodPatterns::default(),
        }
    }
}

impl Options {
    fn from_config(options: &Value) -> Self {
        // anything but a number counts as 0
        let int = |key: &str| {
            let is_set = options.get(key).is_some_and(|v| *v != Value::Null);
            is_set.then(|| sniff_properties::int(options, key, 0))
        };
        let (min_line_length, min_parameters_count) =
            (int("minLineLength"), int("minParametersCount"));
        let is_default = min_line_length.is_none() && min_parameters_count.is_none();
        Options {
            min_line_length: min_line_length.or(is_default.then_some(MIN_LINE_LENGTH)),
            min_parameters_count,
            with_promoted_properties: sniff_properties::bool(
                options,
                "withPromotedProperties",
                false,
            ),
            with_parameters_with_attributes: sniff_properties::bool(
                options,
                "withParametersWithAttributes",
                false,
            ),
            patterns: MethodPatterns::from_config(options),
        }
    }
}

impl Fixer for RequireMultiLineMethodSignature {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireMultiLineMethodSignatureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        with_options(
            RequireMultiLineMethodSignature,
            Options::from_config(options),
            fix_with,
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

fn fix_with(o: &Options, s: &mut Stream) -> bool {
    // Slevomat throws when both are set, so ECS fixes nothing
    if o.min_line_length.is_some() && o.min_parameters_count.is_some() {
        return false;
    }
    fix_unless_aborted(s, |s, aborted| {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !aborted.get()
                && s.is_keyword(Some(i), b"function")
                && let Some((open, close, line)) = signature_to_split(o, s, i, aborted)
            {
                split(s, open, close, &line);
                changed = true;
            }
        }
        changed
    })
}

/// The parentheses of the signature to split, and the text from the start of
/// its line.
fn signature_to_split(
    o: &Options,
    s: &Stream,
    function: usize,
    aborted: &Cell<bool>,
) -> Option<(usize, usize, Vec<u8>)> {
    let (name, open, close, line) = one_line_signature(s, function)?;
    if !s.in_class_like_body(function) {
        return None;
    }
    match o.patterns.skips(&s.at(name).value) {
        Err(InvalidPattern) => {
            aborted.set(true);
            return None;
        }
        Ok(true) => return None,
        Ok(false) => {}
    }
    let parameters = parameter_kinds(s, open, close);
    let is_forced = o.min_line_length == Some(0)
        || parameters.iter().any(|p| {
            o.with_promoted_properties && p.is_promoted
                || o.with_parameters_with_attributes && p.has_attributes
        });
    if !is_forced {
        let spaces = line
            .windows(2)
            .filter(|w| *w == b"( " || *w == b" )")
            .count();
        let length = (line.len() - spaces) as i64;
        if o.min_line_length.is_some_and(|min| length < min)
            || o.min_parameters_count
                .is_some_and(|min| (parameters.len() as i64) < min)
        {
            return None;
        }
    }
    Some((open, close, line))
}

/// The name and the parentheses, and the text from the start of the line.
fn one_line_signature(s: &Stream, function: usize) -> Option<(usize, usize, usize, Vec<u8>)> {
    let mut name = s.next_meaningful(function)?;
    if s.is_punct(Some(name), b"&") {
        name = s.next_meaningful(name)?;
    }
    let (open, close) = parameters(s, name)?;
    let mut end = s.next_punct(function, &[b"{", b";"])?;
    if s.is_punct(Some(end), b"{") {
        end = s.prev_meaningful(end)?;
    }
    let mut line = Vec::new();
    for t in s.tokens()[..function].iter().rev() {
        let start = t.value.iter().rposition(|&c| c == b'\n');
        line.push(&t.value[start.map_or(0, |at| at + 1)..]);
        if start.is_some() {
            break;
        }
    }
    line.reverse();
    let mut line = line.concat();
    for t in &s.tokens()[function..=end] {
        if t.has_newline() {
            return None;
        }
        line.extend_from_slice(&t.value);
    }
    Some((name, open, close, expand_tabs(&line, 0).0))
}

#[derive(Clone, Copy, Default)]
struct ParameterKind {
    has_attributes: bool,
    is_promoted: bool,
}

/// What the parameters between the parentheses are, as File::getMethodParameters
/// of PHP_CodeSniffer tells.
fn parameter_kinds(s: &Stream, open: usize, close: usize) -> Vec<ParameterKind> {
    const MODIFIERS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"readonly",
        b"public(set)",
        b"protected(set)",
        b"private(set)",
    ];
    let mut kinds = Vec::new();
    let mut kind = ParameterKind::default();
    let mut has_variable = false;
    let mut attribute_end = None;
    for i in top_level(s, open, close).chain([close]) {
        if attribute_end.is_some_and(|end| i <= end) {
            continue;
        }
        if s.kind(i) == Kind::AttributeStart {
            kind.has_attributes = true;
            attribute_end = s.attribute_end(i);
        } else if s.kind(i) == Kind::Variable {
            has_variable = true;
        } else if s.is_any_keyword(Some(i), MODIFIERS) {
            kind.is_promoted = true;
        } else if (i == close || s.is_punct(Some(i), b",")) && has_variable {
            kinds.push(std::mem::take(&mut kind));
            has_variable = false;
        }
    }
    kinds
}

fn split(s: &mut Stream, open: usize, close: usize, line: &[u8]) {
    let indent = line.iter().take_while(|&&c| c == b' ').count();
    let line_break = |width: usize| spaces_to_tabs(&[line_end(s), &b" ".repeat(width)].concat());
    let (before_item, before_close) = (line_break(indent + TAB_WIDTH), line_break(indent));
    let mut starts: Vec<usize> = top_level(s, open, close)
        .filter(|&i| s.is_punct(Some(i), b",") && s.next_meaningful(i) != Some(close))
        .collect();
    starts.insert(0, open);
    s.insert_at(close, Token::new(Kind::Whitespace, before_close));
    for start in starts.into_iter().rev() {
        if s.kind(start + 1) == Kind::Whitespace {
            s.remove_at(start + 1);
        }
        s.insert_at(start + 1, Token::new(Kind::Whitespace, before_item.clone()));
    }
}
