use std::cell::Cell;

use regex::bytes::Regex;

use super::slevomat_forbidden_comments::compile_pattern;
use super::slevomat_type_hints_shared::function_name;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::phpcs_file::{PhpcsFile, rtrim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

const MAX_LENGTH: i64 = 120;

/// The patterns of "includedMethodPatterns" and "excludedMethodPatterns", None
/// for one that blink cannot compile.
#[derive(Default)]
pub(super) struct MethodPatterns {
    included: Vec<Option<Regex>>,
    excluded: Vec<Option<Regex>>,
}

/// Slevomat throws on an invalid pattern, so ECS leaves the file as it is.
pub(super) struct InvalidPattern;

impl MethodPatterns {
    pub(super) fn from_config(options: &Value) -> Self {
        let patterns = |key: &str| {
            let list = sniff_properties::strings(options, key).unwrap_or_default();
            list.iter().map(|p| compile_pattern(p)).collect()
        };
        MethodPatterns {
            included: patterns("includedMethodPatterns"),
            excluded: patterns("excludedMethodPatterns"),
        }
    }

    /// The sniff leaves the method with the name alone.
    pub(super) fn skips(&self, name: &[u8]) -> Result<bool, InvalidPattern> {
        if !self.included.is_empty() && !matches(&self.included, name)? {
            return Ok(true);
        }
        matches(&self.excluded, name)
    }
}

fn matches(patterns: &[Option<Regex>], name: &[u8]) -> Result<bool, InvalidPattern> {
    for pattern in patterns {
        if pattern.as_ref().ok_or(InvalidPattern)?.is_match(name) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Runs fix, and brings the file back when it sets the flag.
pub(super) fn fix_unless_aborted(
    s: &mut Stream,
    fix: impl FnOnce(&mut Stream, &Cell<bool>) -> bool,
) -> bool {
    let original = s.render();
    let aborted = Cell::new(false);
    let changed = fix(s, &aborted);
    if !aborted.get() {
        return changed;
    }
    if changed {
        s.replace_range(0, s.len() - 1, lex(&original));
    }
    false
}

/// Joins the lines of a method signature that fits on one.
pub struct RequireSingleLineMethodSignature;

impl Fixer for RequireSingleLineMethodSignature {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireSingleLineMethodSignatureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Others put each promoted property on its own line.
    fn is_opposite(&self) -> bool {
        true
    }

    /// "maxLineLength": the longest line to join to, 0 for any;
    /// "includedMethodPatterns" and "excludedMethodPatterns": the methods to
    /// look at.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let max_length = sniff_properties::int(options, "maxLineLength", MAX_LENGTH);
        let options = (max_length, MethodPatterns::from_config(options));
        with_options(RequireSingleLineMethodSignature, options, |o, s| {
            fix_with(o.0, &o.1, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(MAX_LENGTH, &MethodPatterns::default(), s)
    }
}

fn fix_with(max_length: i64, patterns: &MethodPatterns, s: &mut Stream) -> bool {
    fix_unless_aborted(s, |s, aborted| {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if !aborted.get() && f.is_named_function(i) && f.is_method(i) {
                    process(f, i, max_length, patterns, aborted);
                }
            }
        })
    })
}

fn process(
    f: &PhpcsFixer,
    function: usize,
    max_length: i64,
    patterns: &MethodPatterns,
    aborted: &Cell<bool>,
) {
    let start = f.first_on_line(function);
    let Some(after) = f.find(function + 1..f.len(), |i| f.is(i, b"{") || f.is(i, b";")) else {
        return;
    };
    let end = if f.is(after, b";") {
        after + 1
    } else {
        f.prev_code(after).map_or(after, |last| last + 1)
    };
    if f.line(start) == f.line(end - 1) {
        return;
    }
    match patterns.skips(&function_name(f, function)) {
        Err(InvalidPattern) => return aborted.set(true),
        Ok(true) => return,
        Ok(false) => {}
    }
    if holds_lines(f, start, end) {
        return;
    }
    let signature = join_lines(f, &f.content_of(start..end));
    if max_length == 0 || signature.len() as i64 <= max_length {
        f.changeset(|| f.change_range(start..end, &signature));
    }
}

/// Joining the lines would comment out code or change a string.
fn holds_lines(f: &PhpcsFile, start: usize, end: usize) -> bool {
    let is_line_comment = |i: usize| f.kind(i) == Kind::Comment && !f.orig(i).starts_with(b"/*");
    f.find(start..end, is_line_comment).is_some() || f.has_string_over_lines(start..end)
}

fn join_lines(f: &PhpcsFile, mut v: &[u8]) -> Vec<u8> {
    let mut joined = Vec::with_capacity(v.len());
    while let Some(at) = index_of(v, f.eol) {
        joined.extend_from_slice(&v[..at]);
        joined.push(b' ');
        v = &v[at + f.eol.len()..];
        let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t'));
        v = &v[blanks.count()..];
    }
    joined.extend_from_slice(v);
    let mut out = Vec::with_capacity(joined.len());
    let mut rest = joined.as_slice();
    while let [first, after @ ..] = rest {
        rest = match (first, after) {
            (b'(', [b' ', after @ ..]) => {
                out.push(b'(');
                after
            }
            (b' ', [b')', after @ ..]) => {
                out.push(b')');
                after
            }
            _ => {
                out.push(*first);
                after
            }
        };
    }
    rtrim(&out).to_vec()
}
