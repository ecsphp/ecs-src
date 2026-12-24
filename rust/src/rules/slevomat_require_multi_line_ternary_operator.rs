use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::{ONE_INDENT, ScopeMap, is_inline_then};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Puts the "?" and ":" of a ternary operator on their own lines.
pub struct RequireMultiLineTernaryOperator;

impl Fixer for RequireMultiLineTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireMultiLineTernaryOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut lengths = Lengths {
            line_limit: sniff_properties::int(options, "lineLengthLimit", 0),
            min_expressions: None,
        };
        if options.get("minExpressionsLength").is_some() {
            let min = sniff_properties::int(options, "minExpressionsLength", -1);
            lengths.min_expressions = (min >= 0).then_some(min);
        }
        with_options(RequireMultiLineTernaryOperator, lengths, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Lengths::default(), s)
    }
}

/// A line up to the limit stays, and so does an operator whose two results
/// are no longer than min_expressions.
#[derive(Default)]
struct Lengths {
    line_limit: i64,
    min_expressions: Option<i64>,
}

fn fix_with(lengths: &Lengths, s: &mut Stream) -> bool {
    (0..s.len()).any(|i| s.is_punct(Some(i), b"?"))
        && fix_file(s, |f| {
            let map = ScopeMap::new(f);
            let scopes = f.function_scopes();
            for i in 0..f.len() {
                if is_inline_then(f, i) {
                    process(f, &map, &scopes, i, lengths);
                }
            }
        })
}

fn process(
    f: &PhpcsFixer,
    map: &ScopeMap,
    scopes: &[Option<usize>],
    then: usize,
    lengths: &Lengths,
) {
    let (Some(before_then), Some(next)) = (f.prev_code(then), f.next_code(then)) else {
        return;
    };
    if f.is(before_then, b"(") || map.code[next] == "inline_else" {
        return;
    }
    let Some(or_else) = find_else(f, map, scopes, then) else {
        return;
    };
    let Some(before_else) = f.prev_code(or_else) else {
        return;
    };
    if f.line(then) != f.line(or_else) {
        return;
    }
    let Some(after) = f
        .next_code(find_end(f, map, scopes, then, or_else))
        .filter(|&after| f.is(after, b";"))
    else {
        return;
    };
    let ends_line = |i: usize| match f.kind(i) {
        Kind::Whitespace => f.content(i) == f.eol,
        Kind::Comment => f.content(i).ends_with(f.eol),
        _ => false,
    };
    let Some(line_end) = f.find_last(0..then, ends_line) else {
        return;
    };
    if f.content_of(line_end + 1..after + 1).len() as i64 <= lengths.line_limit {
        return;
    }
    let expressions = f.content_of(then + 1..after).len() as i64;
    if lengths
        .min_expressions
        .is_some_and(|min| min >= expressions)
    {
        return;
    }
    // these would go away
    if f.find(before_then..then, |i| f.is_comment(i)).is_some()
        || f.find(before_else..or_else, |i| f.is_comment(i)).is_some()
    {
        return;
    }
    let Some(first) = f.next_non_space(line_end + 1) else {
        return;
    };
    let mut line_start = f.eol.to_vec();
    line_start.extend(f.content_of(line_end + 1..first));
    line_start.extend_from_slice(ONE_INDENT);
    f.changeset(|| {
        f.remove(before_then + 1..then);
        f.add_before(then, &line_start);
        f.remove(before_else + 1..or_else);
        f.add_before(or_else, &line_start);
    });
}

fn find_else(
    f: &PhpcsFile,
    map: &ScopeMap,
    scopes: &[Option<usize>],
    then: usize,
) -> Option<usize> {
    let mut i = then + 1;
    while i < f.len() {
        if f.is(i, b"(") || f.is(i, b"[") {
            i = f.partner(i).unwrap_or(i);
        } else if map.code[i] == "inline_else" && scopes[i] == scopes[then] {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// The last token of the operator.
fn find_end(
    f: &PhpcsFile,
    map: &ScopeMap,
    scopes: &[Option<usize>],
    then: usize,
    or_else: usize,
) -> usize {
    let is_end = |i: usize| {
        if f.is(i, b")") || f.is(i, b"]") {
            return f.partner(i).is_some_and(|open| open < then);
        }
        if f.is(i, b",") {
            let open = f.find_last(then..i, |j| f.is(j, b"(") || f.opens_short_array(j));
            return open.is_none_or(|open| f.partner(open).is_none_or(|closer| closer < i));
        }
        if map.code[i] == "=>" {
            return f.find_last(then..i, |j| f.opens_short_array(j)).is_none();
        }
        (f.is(i, b";") || f.is(i, b"??") || map.code[i] == ":") && scopes[i] == scopes[or_else]
    };
    let end = f.find(or_else + 1..f.len(), is_end).unwrap_or(f.len());
    f.prev_code(end).unwrap_or(or_else)
}
