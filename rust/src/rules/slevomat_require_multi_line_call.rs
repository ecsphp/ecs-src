use super::slevomat_forbidden_comments::compile_pattern;
use super::slevomat_require_single_line_call::{
    arguments_on_one_line, call_parenthesis, line_end, line_start,
};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::ONE_INDENT;
use crate::stream::Stream;
use crate::token::Kind;
use regex::bytes::Regex;

const MIN_LENGTH: i64 = 121;

/// Puts each argument of a long call on its own line.
#[derive(Clone, Default)]
pub struct RequireMultiLineCall {
    /// The line length to split from: 121 when no option is set, 0 for all calls.
    pub min_line_length: Option<i64>,
    /// How many arguments to split from.
    pub min_parameters_count: Option<i64>,
    /// Calls with these names stay.
    pub excluded: Vec<Regex>,
    /// An option that Slevomat throws on, so nothing is fixed.
    pub is_invalid: bool,
}

impl Fixer for RequireMultiLineCall {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireMultiLineCallSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        let is_set = |key: &str| options.get(key).is_some_and(|v| *v != Value::Null);
        if is_set("minLineLength") {
            rule.min_line_length = Some(config_int(options, "minLineLength", 0));
        }
        if is_set("minParametersCount") {
            rule.min_parameters_count = Some(config_int(options, "minParametersCount", 0));
        }
        if let Some(patterns) = options
            .get("excludedCallPatterns")
            .and_then(Value::as_array)
        {
            rule.excluded.clear();
            for pattern in patterns {
                let pattern = pattern.as_str().unwrap_or("").trim();
                if pattern.is_empty() {
                    continue;
                }
                match compile_pattern(pattern) {
                    Some(pattern) => rule.excluded.push(pattern),
                    None => rule.is_invalid = true,
                }
            }
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // Slevomat throws when both are set
        if self.is_invalid
            || (self.min_line_length.is_some() && self.min_parameters_count.is_some())
        {
            return false;
        }
        let mut rule = self.clone();
        if rule.min_parameters_count.is_none() {
            rule.min_line_length.get_or_insert(MIN_LENGTH);
        }
        fix_file(s, |f| {
            for i in 0..f.len() {
                if let Some(open) = call_parenthesis(f, i) {
                    rule.process(f, i, open);
                }
            }
        })
    }
}

impl RequireMultiLineCall {
    fn should_report(&self, length: usize, is_short: bool, arguments: usize) -> bool {
        if self.min_line_length == Some(0) {
            return true;
        }
        if self
            .min_line_length
            .is_some_and(|min| (length as i64) < min)
            || self
                .min_parameters_count
                .is_some_and(|min| (arguments as i64) < min)
        {
            return false;
        }
        arguments > 1 || !is_short
    }

    fn process(&self, f: &PhpcsFixer, name: usize, open: usize) {
        let Some(closer) = f.partner(open) else {
            return;
        };
        let arguments = arguments(f, open, closer);
        if arguments.is_empty() {
            return;
        }
        let mut lines: Vec<usize> = arguments.iter().map(|&i| f.line(i)).collect();
        lines.extend([f.line(open), f.line(closer)]);
        lines.sort_unstable();
        lines.dedup();
        // the sniff also indents an empty line in a string, which changes its value
        let is_empty_line = |i: usize| f.kind(i) == Kind::String && f.content(i) == f.eol;
        if lines.len() >= arguments.len() + 2
            || is_skipped(f, name, closer)
            || f.find(open + 1..closer, is_empty_line).is_some()
        {
            return;
        }
        let start = line_start(f, open);
        let (call, end) = if f.line(closer) == f.line(name) {
            let call = arguments_on_one_line(f, open, closer);
            (call, line_end(f, closer))
        } else {
            (Vec::new(), line_end(f, open + 1))
        };
        let line = [start.as_slice(), &call, &end].concat();
        let length = String::from_utf8_lossy(&line).chars().count();
        let is_short = trim(&start).len() + trim(&end).len() <= ONE_INDENT.len();
        if !self.should_report(length, is_short, arguments.len()) {
            return;
        }
        let content = f.content(name);
        let call_name = &content[content.iter().take_while(|&&c| c == b'\\').count()..];
        if self.excluded.iter().any(|p| p.is_match(call_name)) {
            return;
        }
        let indent = f.indentation(f.first_code_on_line(name));
        f.changeset(|| {
            for i in open + 1..closer {
                if arguments.contains(&i) {
                    f.remove_space_before(i);
                    f.add_before(i, &[f.eol, &indent, ONE_INDENT].concat());
                } else if f.content(i) == f.eol {
                    f.add(i, ONE_INDENT);
                } else if f.kind(i) == Kind::String {
                    f.replace(i, f.orig(i));
                } else {
                    // claims the token, so the calls in this one wait for the next pass
                    let text = f.content(i).to_vec();
                    f.replace_tabs(i, &text);
                }
            }
            f.add_before(closer, &[f.eol, &indent].concat());
        });
    }
}

/// The first token of each argument.
fn arguments(f: &PhpcsFile, open: usize, closer: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut level = 0;
    for i in open..closer {
        let closes_array = || f.partner(i).is_some_and(|open| f.opens_short_array(open));
        if i > open && (f.is(i, b"(") || f.opens_short_array(i)) {
            level += 1;
        } else if f.is(i, b")") || (f.is(i, b"]") && closes_array()) {
            level -= 1;
        } else if i == open || (f.is(i, b",") && level == 0) {
            starts.extend(f.next_code(i).filter(|&start| start < closer));
        }
    }
    starts
}

/// The call is in the arguments of one on the same line, or another one with
/// arguments follows.
fn is_skipped(f: &PhpcsFile, name: usize, closer: usize) -> bool {
    let call_end = |i: usize| {
        let open = f.next_code(i).filter(|&open| f.is(open, b"("))?;
        f.partner(open).map(|end| (open, end))
    };
    let holds_call = |i: usize| f.is_name(i) && call_end(i).is_some_and(|(_, end)| end > name);
    let follows = |i: usize| {
        f.is_name(i)
            && call_end(i).is_some_and(|(open, end)| {
                f.line(end) == f.line(name) && f.next_code(open) != Some(end)
            })
    };
    f.find(f.first_code_on_line(name)..name, holds_call)
        .is_some()
        || f.find(closer + 1..f.last_on_line(closer) + 1, follows)
            .is_some()
}
