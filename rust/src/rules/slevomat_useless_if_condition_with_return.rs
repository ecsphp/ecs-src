use crate::calls::{punct, relex, space};
use crate::conditions::{is_boolean, is_boolean_literal, negate};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::statements::{braces, condition, spaces_to_tabs};
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// "if ($a > 1) { return true; } return false;" -> "return $a > 1;".
pub struct UselessIfConditionWithReturn;

impl Fixer for UselessIfConditionWithReturn {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/UselessIfConditionWithReturnSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let key = "assumeAllConditionExpressionsAreAlreadyBoolean";
        let assume_boolean = sniff_properties::bool(options, key, false);
        with_options(UselessIfConditionWithReturn, assume_boolean, |&v, s| {
            fix_with(v, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

/// With assume_boolean every condition is taken for a boolean.
fn fix_with(assume_boolean: bool, s: &mut Stream) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if s.is_keyword(Some(i), b"if")
            && let Some((end, tokens)) = only_return(s, i, assume_boolean)
        {
            s.replace_range(i, end, tokens);
            changed = true;
        }
    }
    if changed {
        relex(s);
    }
    changed
}

/// The tokens for the if at i and what it ends with.
fn only_return(s: &Stream, i: usize, assume_boolean: bool) -> Option<(usize, Vec<Token>)> {
    let (open, close) = condition(s, i)?;
    let (then_open, then_close) = braces(s, i)?;
    let (then_value, then_end) = returned_boolean(s, then_open)?;
    let next = s.next_meaningful(then_close)?;
    let (value, end) = if s.is_keyword(Some(next), b"else") {
        let (else_open, else_close) = braces(s, next)?;
        let (value, end) = returned_boolean(s, else_open)?;
        (
            value,
            (s.next_meaningful(end) == Some(else_close)).then_some(else_close)?,
        )
    } else {
        // after "else if" or "if ($a) if ($b)" the return belongs to more than this if
        let before = s.prev_meaningful(i);
        if !before.is_none_or(|p| {
            s.kind(p) == Kind::OpenTag || s.is_any_punct(before, &[b";", b"{", b"}", b":"])
        }) {
            return None;
        }
        returned_boolean(s, then_close)?
    };
    let is_true = |value: usize| s.at(value).value.eq_ignore_ascii_case(b"true");
    if s.next_meaningful(then_end) != Some(then_close)
        || is_true(then_value) == is_true(value)
        || s.has_comment(i, end)
        || !(assume_boolean || is_boolean(s, open + 1, close - 1))
    {
        return None;
    }
    let value = match is_true(then_value) {
        true => {
            let tokens = s.tokens()[open + 1..close].iter();
            tokens.flat_map(|t| t.value.iter().copied()).collect()
        }
        false => negate(s, open + 1, close - 1),
    };
    let out = vec![
        Token::new(Kind::Keyword, b"return"),
        space(),
        Token::new(Kind::Unknown, spaces_to_tabs(&value)),
        punct(b";"),
    ];
    Some((end, out))
}

/// The boolean and the ";" of the "return true;" right after the token at i.
fn returned_boolean(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let keyword = s
        .next_meaningful(i)
        .filter(|&n| s.is_keyword(Some(n), b"return"))?;
    let mut value = s.next_meaningful(keyword)?;
    if s.is_punct(Some(value), b"\\") {
        value += 1;
    }
    if !is_boolean_literal(s, value) {
        return None;
    }
    let end = s
        .next_meaningful(value)
        .filter(|&end| s.is_punct(Some(end), b";"))?;
    Some((value, end))
}
