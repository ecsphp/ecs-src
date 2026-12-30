use super::yield_from_array_to_yields::is_yield_from;
use crate::array_items::opens_array;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::through_first_break;
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::phpcs::cast_close;
use crate::statements::{identifier_end, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes parentheses that change nothing: "return ($a);" -> "return $a;".
#[derive(Clone, Copy, Default)]
pub struct UselessParentheses {
    /// Keeps those around a ternary condition with "&&", "||" or a line break.
    pub ignore_complex_ternary: bool,
    /// Also removes those in "(new A())->b()".
    pub check_around_new: bool,
}

impl Fixer for UselessParentheses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/UselessParenthesesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options
            .get("ignoreComplexTernaryConditions")
            .and_then(Value::as_bool)
        {
            rule.ignore_complex_ternary = v;
        }
        if let Some(v) = options.get("enableCheckAroundNew").and_then(Value::as_bool) {
            rule.check_around_new = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            loop {
                let found: Vec<Parentheses> = code_tokens(s)
                    .into_iter()
                    .filter_map(|i| Parentheses::new(s, i, *self).filter(Parentheses::are_useless))
                    .collect();
                if found.is_empty() {
                    return changed;
                }
                let ranges: Vec<(usize, usize)> = found
                    .iter()
                    .flat_map(|p| [(p.open, p.first - 1), (p.last + 1, p.close)])
                    .collect();
                drop(found);
                for (from, to) in ranges {
                    for i in from..=to {
                        s.clear(i);
                    }
                    // "return(a())"
                    let last = s.tokens()[..from]
                        .iter()
                        .rev()
                        .find_map(|t| t.value.last().copied());
                    let next = s.tokens()[to..]
                        .iter()
                        .find_map(|t| t.value.first().copied());
                    let is_word =
                        |c: u8| c == b'_' || c == b'\\' || c >= 0x80 || c.is_ascii_alphanumeric();
                    if last.is_some_and(is_word) && next.is_some_and(is_word) {
                        s.set(from, Token::new(Kind::Whitespace, b" "));
                    }
                }
                relex(s);
                changed = true;
            }
        })
    }
}

struct Parentheses<'a> {
    rule: UselessParentheses,
    s: &'a Stream,
    open: usize,
    close: usize,
    /// The code around them.
    before: Option<usize>,
    after: Option<usize>,
    /// The code in them.
    first: usize,
    last: usize,
}

/// The operators the sniff knows; within a group they bind the same.
fn operator_group(s: &Stream, i: Option<usize>) -> Option<u8> {
    let t = s.at(i?);
    if t.kind != Kind::Punct {
        return None;
    }
    match t.value.as_slice() {
        b"**" => Some(1),
        b"*" | b"/" => Some(2),
        b"%" => Some(3),
        b"+" | b"-" => Some(4),
        b"." => Some(5),
        _ => None,
    }
}

fn is_comparison(s: &Stream, i: Option<usize>) -> bool {
    const COMPARISONS: &[&[u8]] = &[
        b"==", b"!=", b"<>", b"===", b"!==", b"<=", b">=", b"<", b">", b"<=>", b"??",
    ];
    s.is_any_punct(i, COMPARISONS)
}

/// How tight an operator binds. The ones that set a variable are not in use here.
fn precedence(s: &Stream, i: usize) -> Option<u8> {
    if s.is_keyword(Some(i), b"instanceof") {
        return Some(15);
    }
    if is_low_boolean(s, Some(i)) {
        return Some(0);
    }
    if s.kind(i) != Kind::Punct {
        return None;
    }
    Some(match s.at(i).value.as_slice() {
        b"?" | b":" => 1,
        b"??" => 2,
        b"||" => 3,
        b"&&" => 4,
        b"|" => 5,
        b"^" => 6,
        b"&" => 7,
        b"==" | b"!=" | b"===" | b"!==" | b"<>" | b"<=>" => 8,
        b"<" | b">" | b"<=" | b">=" => 9,
        b"." => 10,
        b"<<" | b">>" => 11,
        b"+" | b"-" => 12,
        b"*" | b"/" | b"%" => 13,
        b"**" => 14,
        _ => return None,
    })
}

fn is_low_boolean(s: &Stream, i: Option<usize>) -> bool {
    s.is_any_keyword(i, &[b"and", b"or", b"xor"])
}

fn is_boolean(s: &Stream, i: Option<usize>) -> bool {
    s.is_any_punct(i, &[b"&&", b"||"]) || is_low_boolean(s, i)
}

/// The whitespace at i has a line break right after a token or a line break:
/// PHP_CodeSniffer's whitespace token that is the line break alone.
fn has_empty_line_end(s: &Stream, i: usize) -> bool {
    if s.kind(i) != Kind::Whitespace {
        return false;
    }
    let mut rest = &s.at(i).value[..];
    // a line comment owns its line break
    if i > 0 && s.at(i - 1).is_line_comment() {
        rest = &rest[through_first_break(rest).len()..];
    }
    while !rest.is_empty() {
        let line = through_first_break(rest);
        if matches!(line, b"\n" | b"\r\n" | b"\r") {
            return true;
        }
        rest = &rest[line.len()..];
    }
    false
}

/// The "?" of a ternary, not of a nullable type.
fn is_ternary(s: &Stream, i: Option<usize>) -> bool {
    if !s.is_punct(i, b"?") {
        return false;
    }
    let Some(p) = i.and_then(|i| s.prev_meaningful(i)) else {
        return false;
    };
    !s.is_any_punct(Some(p), &[b"(", b",", b":"])
        && s.kind(p) != Kind::AttributeEnd
        && !s.is_property_modifier(p)
        && !s.is_any_keyword(Some(p), &[b"const", b"final", b"abstract"])
}

impl<'a> Parentheses<'a> {
    /// None for those of calls, declarations, control structures and casts.
    fn new(s: &'a Stream, open: usize, rule: UselessParentheses) -> Option<Self> {
        if !s.is_punct(Some(open), b"(") || cast_close(s, open).is_some() {
            return None;
        }
        let close = s.match_forward(open)?;
        let before = s.prev_meaningful(open);
        if before.is_some_and(|p| belong_to(s, p)) {
            return None;
        }
        let first = s.next_meaningful(open)?;
        let last = s.prev_meaningful(close)?;
        let after = s.next_meaningful(close);
        let starters: &[&[u8]] = &[
            b"clone",
            b"yield",
            b"require",
            b"require_once",
            b"include",
            b"include_once",
        ];
        let casts_array = cast_close(s, first).is_some_and(|close| {
            s.tokens()[first..close]
                .iter()
                .any(|t| t.value.eq_ignore_ascii_case(b"array"))
        });
        if first >= close
            || s.is_any_keyword(Some(first), starters)
            || is_yield_from(s, first)
            || casts_array
            || (open..close).any(|i| s.is_punct(Some(i), b"="))
            || s.is_punct(after, b"(")
        {
            return None;
        }
        Some(Parentheses {
            s,
            rule,
            open,
            close,
            before,
            after,
            first,
            last,
        })
    }

    fn inside(&self) -> std::ops::Range<usize> {
        self.open + 1..self.close
    }

    fn are_useless(&self) -> bool {
        self.are_around_ternary_condition()
            || self.are_around_case()
            || self.are_around_variable_or_call()
            || self.are_around_string()
            || self.are_around_operators()
            || self.are_around_new()
    }

    /// Something around them binds tighter than an operator in them.
    fn are_bound(&self) -> bool {
        self.are_dereferenced() || self.s.is_keyword(self.before, b"instanceof")
    }

    /// "(...)->a", "(...)[0]", "(...) ** 2" and "(...) instanceof A"
    fn are_dereferenced(&self) -> bool {
        let operators: &[&[u8]] = &[b"->", b"?->", b"::", b"[", b"{", b"**"];
        self.s.is_any_punct(self.after, operators) || self.s.is_keyword(self.after, b"instanceof")
    }

    /// "($a) ? 1 : 2"
    fn are_around_ternary_condition(&self) -> bool {
        let s = self.s;
        if !is_ternary(s, self.after)
            || s.is_punct(self.before, b"!")
            || is_comparison(s, self.before)
            || is_boolean(s, self.before)
            || !self.bind_tighter()
        {
            return false;
        }
        if self.rule.ignore_complex_ternary
            && self
                .inside()
                .any(|i| is_boolean(s, Some(i)) || has_empty_line_end(s, i))
        {
            return false;
        }
        let is_loose = |i: usize| {
            let t = s.at(i);
            let assigns = t.kind == Kind::Punct
                && t.value.len() > 1
                && t.value.ends_with(b"=")
                && !is_comparison(s, Some(i));
            assigns
                || is_ternary(s, Some(i))
                || is_low_boolean(s, Some(i))
                || s.is_any_keyword(Some(i), &[b"fn", b"throw", b"print"])
        };
        !self.inside().any(is_loose)
    }

    /// "case ($a):"
    fn are_around_case(&self) -> bool {
        self.s.is_keyword(self.before, b"case") && self.s.is_punct(self.after, b":")
    }

    fn are_around_variable_or_call(&self) -> bool {
        let s = self.s;
        let first = self.first;
        if s.is_keyword(Some(first), b"new")
            || (s.is_punct(Some(first), b"(") && cast_close(s, first).is_none())
            || self.inside().any(|i| operator_group(s, Some(i)).is_some())
            || s.is_keyword(self.before, b"case")
            || is_boolean(s, self.before)
            || is_ternary(s, self.after)
            || s.is_punct(self.after, b">>")
            || self.starts_with_string()
        {
            return false;
        }
        let is_negated = s.is_punct(Some(first), b"!");
        let operand = match is_negated {
            true => s.next_meaningful(first),
            false => Some(first),
        };
        let Some(operand) = operand else { return false };
        let is_call = |name: usize| s.is_punct(s.next_meaningful(name), b"(");
        let is_literal = [&b"true"[..], b"false", b"null"]
            .iter()
            .any(|word| s.at(operand).value.eq_ignore_ascii_case(word));
        let is_name =
            (s.kind(operand) == Kind::Ident && !is_literal) || s.is_punct(Some(operand), b"\\");
        let is_class = is_name || s.is_keyword(Some(operand), b"static");
        let is_plain = is_class || s.kind(operand) == Kind::Variable;
        let mut end = if is_plain {
            let name_end = (operand..self.close)
                .take_while(|&i| s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\"))
                .last();
            let called = name_end.filter(|&end| is_call(end) && !is_negated);
            let Some(end) = identifier_end(s, operand).or(called) else {
                return false;
            };
            end
        } else {
            let open = (operand + 1..self.close)
                .find(|&i| s.is_punct(Some(i), b"(") && cast_close(s, i).is_none());
            let Some(close) = open.and_then(|open| s.match_forward(open)) else {
                return false;
            };
            close
        };
        while is_plain && let Some(next) = s.next_meaningful(end).filter(|_| is_call(end)) {
            let Some(close) = s.match_forward(next) else {
                return false;
            };
            end = close;
        }
        end == self.last
            && ((is_plain && !is_negated) || (!self.are_dereferenced() && self.bind_tighter()))
    }

    /// What is in them binds tighter than what is around them.
    fn bind_tighter(&self) -> bool {
        let s = self.s;
        let mut loosest = u8::MAX;
        let mut i = self.open;
        while i + 1 < self.close {
            i += 1;
            if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
                i = s.match_forward(i).unwrap_or(i);
            } else if let Some(level) = precedence(s, i) {
                loosest = loosest.min(level);
            }
        }
        if loosest == u8::MAX {
            // "1 . 2" is no number, unlike "1.2"
            return s.kind(self.last) != Kind::Number || !s.is_punct(self.before, b".");
        }
        !s.is_any_punct(self.before, &[b"!", b"@"])
            && [self.before, self.after]
                .iter()
                .all(|i| i.and_then(|i| precedence(s, i)).is_none_or(|p| p < loosest))
    }

    fn starts_with_string(&self) -> bool {
        let t = self.s.at(self.first);
        t.is_literal() && !t.starts_heredoc()
    }

    /// "('a')"
    fn are_around_string(&self) -> bool {
        self.first == self.last
            && self.starts_with_string()
            && !self.s.is_keyword(self.before, b"instanceof")
    }

    /// "$a = ($b + $c);" and "$a + ($b + $c)"
    fn are_around_operators(&self) -> bool {
        let s = self.s;
        let (before, after) = (self.before, self.after);
        if s.is_keyword(Some(self.first), b"new")
            || is_boolean(s, before)
            || is_boolean(s, after)
            || s.is_any_punct(before, &[b"!", b"@"])
            || self.are_bound()
        {
            return false;
        }
        let is_minus = s.is_punct(before, b"-");
        if is_minus
            && before
                .and_then(|b| s.prev_meaningful(b))
                .is_none_or(|p| s.kind(p) != Kind::Number)
        {
            return false;
        }
        let mut operators = Vec::new();
        let mut i = self.open;
        while i + 1 < self.close {
            i += 1;
            let at = Some(i);
            if is_ternary(s, at)
                || s.is_any_punct(at, &[b"&", b"|", b"^", b"<<", b">>"])
                || is_comparison(s, at)
            {
                return false;
            }
            if s.is_punct(at, b"(") {
                i = s.match_forward(i).unwrap_or(i);
            } else if operator_group(s, at).is_some() {
                operators.push(i);
            }
        }
        let (Some(&first), Some(&last)) = (operators.first(), operators.last()) else {
            return false;
        };
        if operators.len() > 1 && !(s.is_punct(before, b"=") && s.is_punct(after, b";")) {
            return false;
        }
        let is_first = |v: &[&[u8]]| s.is_any_punct(Some(first), v);
        if let Some(group) = operator_group(s, before)
            && (operator_group(s, Some(first)) != Some(group)
                || (is_minus && is_first(&[b"+", b"-"]))
                || (s.is_punct(before, b"/") && is_first(&[b"/", b"*"]))
                || (s.is_punct(before, b"%") && is_first(&[b"%"]))
                // "1 + +$a"
                || (s.is_punct(before, b"+") && first == self.first))
        {
            return false;
        }
        // "." binds looser than them
        if is_first(&[b"."])
            && [before, after]
                .iter()
                .any(|&i| s.is_any_punct(i, &[b"<<", b">>"]))
        {
            return false;
        }
        operator_group(s, after).is_none_or(|group| operator_group(s, Some(last)) == Some(group))
    }

    /// "$a = (new A);"
    fn are_around_new(&self) -> bool {
        let s = self.s;
        let ends_array = || {
            let open = self.after.and_then(|after| s.match_backward(after));
            s.is_punct(self.after, b"]") && open.is_some_and(|open| opens_array(s, open))
        };
        let is_receiver = || {
            self.rule.check_around_new
                && s.is_any_punct(self.after, &[b"->", b"?->"])
                && s.is_punct(Some(self.last), b")")
        };
        s.is_keyword(Some(self.first), b"new")
            && (s.is_any_punct(self.after, &[b",", b";"]) || ends_array() || is_receiver())
    }
}

/// The token at p before a "(" calls, declares, casts or offsets something with it.
fn belong_to(s: &Stream, p: usize) -> bool {
    const OWNERS: &[&[u8]] = &[
        b"isset",
        b"unset",
        b"empty",
        b"function",
        b"fn",
        b"use",
        b"class",
        b"new",
        b"static",
        b"exit",
        b"die",
        b"eval",
        b"list",
        b"include",
        b"include_once",
        b"require",
        b"require_once",
        b"match",
        b"array",
        b"while",
        b"for",
        b"foreach",
        b"switch",
        b"if",
        b"elseif",
        b"catch",
        b"declare",
    ];
    let t = s.at(p);
    if s.is_punct(Some(p), b"&") {
        return s.is_any_keyword(s.prev_meaningful(p), &[b"function", b"fn"]);
    }
    matches!(t.kind, Kind::Ident | Kind::Variable)
        || s.is_any_punct(Some(p), &[b")", b"]", b"}", b"~"])
        || s.is_any_keyword(Some(p), OWNERS)
        || s.is_member_name(p)
        || s.is_keyword(s.prev_meaningful(p), b"function")
}
