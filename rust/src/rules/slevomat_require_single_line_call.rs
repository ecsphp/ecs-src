use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs_file::{PhpcsFile, rtrim, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;
use crate::token::Kind;

/// Joins the lines of a call with simple arguments that fits on one.
#[derive(Clone, Copy)]
pub struct RequireSingleLineCall {
    /// The longest line to make, 0 for any length.
    pub max_line_length: i64,
    /// Also joins calls with a closure, an array or a call in their arguments.
    pub with_complex_parameters: bool,
}

impl Default for RequireSingleLineCall {
    fn default() -> Self {
        RequireSingleLineCall {
            max_line_length: 120,
            with_complex_parameters: false,
        }
    }
}

impl Fixer for RequireSingleLineCall {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/RequireSingleLineCallSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if options.get("maxLineLength").is_some() {
            rule.max_line_length = config_int(options, "maxLineLength", 120);
        }
        if let Some(v) = options
            .get("ignoreWithComplexParameter")
            .and_then(Value::as_bool)
        {
            rule.with_complex_parameters = !v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if let Some(open) = call_parenthesis(f, i) {
                    self.process(f, i, open);
                }
            }
        })
    }
}

impl RequireSingleLineCall {
    fn process(&self, f: &PhpcsFixer, name: usize, open: usize) {
        let Some(closer) = f.partner(open) else {
            return;
        };
        if f.line(open) == f.line(closer) || is_in_call(f, name) {
            return;
        }
        let is_complex = |i: usize| {
            f.kind(i) == Kind::Comment
                || f.toks[i].heredoc
                || (!self.with_complex_parameters
                    && (f.is_keyword(i, b"fn")
                        || (f.is_keyword(i, b"function") && f.is_closure(i))
                        || f.opens_short_array(i)
                        || (f.is_name(i) && f.is(f.next_code(i), b"("))))
        };
        if f.find(open + 1..closer, is_complex).is_some() || f.has_string_over_lines(open..closer) {
            return;
        }
        let call = arguments_on_one_line(f, open, closer);
        let length = line_start(f, open).len() + call.len() + line_end(f, closer).len();
        if self.max_line_length != 0 && length as i64 > self.max_line_length {
            return;
        }
        f.changeset(|| {
            f.add(open, &call);
            f.remove(open + 1..closer);
        });
    }
}

/// The call is an argument of another one.
fn is_in_call(f: &PhpcsFile, name: usize) -> bool {
    let mut around = f.enclosing(name);
    while let Some(open) = around {
        let before = f.prev_code(open);
        if f.is(open, b"(") && before.is_some_and(|before| f.is_plain_name(before)) {
            return true;
        }
        let closes_scope = || f.partner(open).is_some_and(|closer| f.closes_scope(closer));
        if f.is(open, b"{")
            && closes_scope()
            && f.brace_owner(open)
                .is_some_and(|owner| f.is_named_function(owner))
        {
            return false;
        }
        around = f.enclosing(open);
    }
    false
}

/// The "(" of the call of the name at i.
pub(super) fn call_parenthesis(f: &PhpcsFile, i: usize) -> Option<usize> {
    if !f.is_name(i) && !f.is_class_keyword(i) {
        return None;
    }
    let open = f.next_code(i).filter(|&open| f.is(open, b"("))?;
    let mut prev = f.prev_code(i);
    if f.is(prev, b"&") {
        prev = prev.and_then(|prev| f.prev_code(prev));
    }
    (!f.is_keyword(prev, b"function")).then_some(open)
}

/// The line up to i.
pub(super) fn line_start(f: &PhpcsFile, i: usize) -> Vec<u8> {
    f.content_of(f.first_on_line(i)..i + 1)
}

/// The line from i on.
pub(super) fn line_end(f: &PhpcsFile, i: usize) -> Vec<u8> {
    let next = f.last_on_line(i) + 1;
    if next >= f.len() {
        return Vec::new();
    }
    rtrim(&f.content_of(i..next)).to_vec()
}

pub(super) fn arguments_on_one_line(f: &PhpcsFile, open: usize, closer: usize) -> Vec<u8> {
    let last = f.prev_code(closer).filter(|&last| f.is(last, b","));
    let end = last.unwrap_or(closer);
    let mut out = Vec::new();
    let mut i = open + 1;
    while i < end {
        if f.is(i, b",")
            && let Some(next) = f.next_code(i).filter(|&next| f.is(next, b")"))
        {
            i = next;
            continue;
        }
        let is_space = f.kind(i) == Kind::Whitespace;
        if is_space && f.content(i) == f.eol {
            if f.is(i - 1, b",") {
                out.push(b' ');
            }
        } else if !is_space || f.column(i) != 1 {
            out.extend_from_slice(f.content(i));
        }
        i += 1;
    }
    trim(&out).to_vec()
}
