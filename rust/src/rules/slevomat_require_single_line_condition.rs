use super::slevomat_require_single_line_call::line_start;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, rtrim, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Joins the lines of a condition that fits on one, or is just one expression.
pub struct RequireSingleLineCondition;

impl Fixer for RequireSingleLineCondition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireSingleLineConditionSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    /// RequireMultiLineCondition splits them.
    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let defaults = Options::default();
        let options = Options {
            checked: Checked::from_config(options),
            max_line_length: sniff_properties::int(
                options,
                "maxLineLength",
                defaults.max_line_length,
            ),
            always_for_simple_conditions: sniff_properties::bool(
                options,
                "alwaysForSimpleConditions",
                defaults.always_for_simple_conditions,
            ),
        };
        with_options(RequireSingleLineCondition, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Options::default(), s)
    }
}

/// AbstractLineCondition's checkedControlStructures, of "if", "while" and
/// "do". None for all of them.
#[derive(Default)]
pub(super) struct Checked(Option<Vec<String>>);

impl Checked {
    pub(super) fn from_config(options: &Value) -> Self {
        Checked(sniff_properties::strings(
            options,
            "checkedControlStructures",
        ))
    }

    fn checks(&self, name: &str) -> bool {
        self.0
            .as_ref()
            .is_none_or(|all| all.iter().any(|v| v == name))
    }

    /// The keyword, in lower case, has a condition to check.
    pub(super) fn takes(&self, keyword: &[u8]) -> bool {
        match keyword {
            b"if" | b"elseif" => self.checks("if"),
            b"while" => self.checks("while") || self.checks("do"),
            _ => false,
        }
    }

    /// The "while" of a loop with a body, or the one that ends a "do", is
    /// left out.
    pub(super) fn skips_while(&self, has_body: bool) -> bool {
        !self.checks(if has_body { "while" } else { "do" })
    }
}

struct Options {
    checked: Checked,
    max_line_length: i64,
    always_for_simple_conditions: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            checked: Checked::default(),
            max_line_length: 120,
            always_for_simple_conditions: true,
        }
    }
}

fn fix_with(options: &Options, s: &mut Stream) -> bool {
    fix_file(s, |f| {
        for i in 0..f.len() {
            if f.kind(i) == Kind::Keyword && options.checked.takes(&f.orig(i).to_ascii_lowercase())
            {
                process(f, i, options);
            }
        }
    })
}

fn process(f: &PhpcsFixer, keyword: usize, options: &Options) {
    let Some(open) = f.next_code(keyword).filter(|&open| f.is(open, b"(")) else {
        return;
    };
    let Some(closer) = f.partner(open) else {
        return;
    };
    if f.is_keyword(keyword, b"while")
        && options.checked.skips_while(f.is(f.next_code(closer), b"{"))
    {
        return;
    }
    if f.line(open) == f.line(closer)
        || f.find(open..closer, |i| f.kind(i) == Kind::Comment)
            .is_some()
        || f.has_string_over_lines(open..closer)
    {
        return;
    }
    let condition = join_lines(f, &f.content_of(open + 1..closer));
    let is_operator = |i: usize| {
        f.is(i, b"&&") || f.is(i, b"||") || f.is_any_keyword(i, &[b"and", b"or", b"xor"])
    };
    let length = line_start(f, open).len()
        + condition.len()
        + rtrim(&f.content_of(closer..f.last_on_line(closer) + 1)).len();
    let fits = options.max_line_length == 0 || length as i64 <= options.max_line_length;
    let is_simple = f.find(open..closer, is_operator).is_none();
    if !fits && !(is_simple && options.always_for_simple_conditions) {
        return;
    }
    f.changeset(|| {
        f.add(open, &condition);
        f.remove(open + 1..closer);
    });
}

fn join_lines(f: &PhpcsFile, mut v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    while let Some(at) = index_of(v, f.eol) {
        out.extend_from_slice(&v[..at]);
        out.push(b' ');
        v = &v[at + f.eol.len()..];
        let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t'));
        v = &v[blanks.count()..];
    }
    out.extend_from_slice(v);
    trim(&out).to_vec()
}
