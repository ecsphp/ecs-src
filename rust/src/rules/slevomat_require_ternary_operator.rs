use crate::calls::{punct, relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::line_end;
use crate::sniff_properties;
use crate::statements::{braces, condition, identifier_end, with_joined_space};
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// "if ($a) { return 1; } else { return 2; }" -> "return $a ? 1 : 2;", also
/// when both set the same variable.
pub struct RequireTernaryOperator;

impl Fixer for RequireTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireTernaryOperatorSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Only a file with an else to fold into the ternary.
    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"else")
    }

    /// "ignoreMultiLine": statements over several lines stay.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let ignore_multi_line = sniff_properties::bool(options, "ignoreMultiLine", false);
        with_options(RequireTernaryOperator, ignore_multi_line, |&ignore, s| {
            RequireTernaryOperator.is_candidate(s) && fix_with(ignore, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

fn fix_with(ignore_multi_line: bool, s: &mut Stream) -> bool {
    with_joined_space(s, |s| {
        let mut changed = false;
        // from the end, so an inner if goes before the one around it
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"if")
                && let Some((end, tokens)) = ternary(s, i, ignore_multi_line)
            {
                s.replace_range(i, end, tokens);
                relex(s);
                changed = true;
            }
        }
        changed
    })
}

/// The tokens for the if at i and its else, which ends at the given token.
fn ternary(s: &Stream, i: usize, ignore_multi_line: bool) -> Option<(usize, Vec<Token>)> {
    let (condition_open, condition_close) = condition(s, i)?;
    let (then_open, then_close) = braces(s, i)?;
    let otherwise = s
        .next_meaningful(then_close)
        .filter(|&n| s.is_keyword(Some(n), b"else"))?;
    let (else_open, else_close) = braces(s, otherwise)?;
    let then_end = only_statement(s, then_open, then_close)?;
    let else_end = only_statement(s, else_open, else_close)?;
    let range = |from: usize, to: usize| &s.tokens()[from..to];
    let is_low = |t: &Token| {
        t.kind == Kind::Keyword
            && [&b"and"[..], b"or", b"xor"]
                .iter()
                .any(|word| t.value.eq_ignore_ascii_case(word))
    };
    if range(condition_open, condition_close).iter().any(is_low)
        || range(then_open, then_close).iter().any(is_low)
        || range(else_open, else_close).iter().any(is_low)
    {
        return None;
    }

    let then_start = s.next_meaningful(then_open)?;
    let else_start = s.next_meaningful(else_open)?;
    if ignore_multi_line
        && (has_empty_line_break(s, then_start, then_end)
            || has_empty_line_break(s, else_start, else_end))
    {
        return None;
    }
    let mut out = Vec::new();
    let (then_value, else_value);
    let is_return = |j| s.is_keyword(Some(j), b"return");
    if is_return(then_start) && is_return(else_start) {
        then_value = s.next_meaningful(then_start)?;
        else_value = s.next_meaningful(else_start)?;
        out.push(Token::new(Kind::Keyword, b"return"));
        if condition_open == i + 1 {
            out.push(space());
        }
        out.extend_from_slice(range(i + 1, condition_open));
    } else {
        then_value = assigned_value(s, then_start)?;
        else_value = assigned_value(s, else_start)?;
        let name = &range(then_start, identifier_end(s, then_start)? + 1);
        let else_name = &range(else_start, identifier_end(s, else_start)? + 1);
        if !name
            .iter()
            .map(|t| &t.value)
            .eq(else_name.iter().map(|t| &t.value))
        {
            return None;
        }
        out.extend_from_slice(name);
        out.extend([space(), punct(b"="), space()]);
    }
    if then_value >= then_end || else_value >= else_end {
        return None;
    }
    // "if ($a = b())" has to keep them
    let needs_parentheses = binds_looser(s, condition_open, condition_close);
    out.extend(needs_parentheses.then(|| punct(b"(")));
    out.extend_from_slice(range(condition_open + 1, condition_close));
    out.extend(needs_parentheses.then(|| punct(b")")));
    out.extend([space(), punct(b"?"), space()]);
    out.extend_from_slice(range(then_value, then_end));
    out.extend([space(), punct(b":"), space()]);
    out.extend_from_slice(range(else_value, else_end + 1));
    Some((else_close, out))
}

/// The ";" of the only statement between the braces, when that has no ternary
/// and there are no comments.
fn only_statement(s: &Stream, open: usize, close: usize) -> Option<usize> {
    let end = s.next_punct(open, &[b";"]).filter(|&end| end < close)?;
    let has_ternary = || {
        let body = Stream::new(s.tokens()[open + 1..end].to_vec());
        !ternaries(&body).is_empty()
    };
    (s.next_meaningful(end) == Some(close) && !s.has_comment(open, close) && !has_ternary())
        .then_some(end)
}

/// PHP_CodeSniffer has a whitespace token that is just a line break between
/// the tokens: the space starts with one or holds a blank line.
fn has_empty_line_break(s: &Stream, start: usize, end: usize) -> bool {
    let eol = line_end(s);
    (start + 1..end).any(|i| {
        let v = &s.at(i).value;
        s.kind(i) == Kind::Whitespace
            && (v.starts_with(eol) || v.windows(eol.len() * 2).any(|w| w == eol.repeat(2)))
    })
}

/// The first token after the "=" of "$a = ...", but not of "$a = &$b".
fn assigned_value(s: &Stream, i: usize) -> Option<usize> {
    let equals = s
        .next_meaningful(identifier_end(s, i)?)
        .filter(|&n| s.is_punct(Some(n), b"="))?;
    s.next_meaningful(equals)
        .filter(|&value| !s.is_punct(Some(value), b"&"))
}

/// Something between the parentheses binds looser than a "?" after it.
fn binds_looser(s: &Stream, open: usize, close: usize) -> bool {
    let mut i = open;
    while i + 1 < close {
        i += 1;
        let t = s.at(i);
        match t.kind {
            Kind::Punct if matches!(t.value.as_slice(), b"(" | b"[" | b"{") => {
                i = s.match_forward(i).unwrap_or(i);
            }
            Kind::Punct if matches!(t.value.as_slice(), b"==" | b"!=" | b"<=" | b">=") => {}
            Kind::Punct if matches!(t.value.as_slice(), b"===" | b"!==" | b"=>") => {}
            Kind::Punct if t.value == b"?" || t.value.ends_with(b"=") => return true,
            Kind::Keyword => {
                let loose: &[&[u8]] = &[
                    b"fn",
                    b"throw",
                    b"yield",
                    b"print",
                    b"include",
                    b"include_once",
                    b"require",
                    b"require_once",
                ];
                if s.is_any_keyword(Some(i), loose) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
