use super::binary_operator_spaces::is_binary_operator;
use super::no_whitespace_before_comma_in_array::opens_instantiation;
use super::unary_operator_spaces::{is_dynamic_brace_close, is_predecessor};
use crate::calls::{block_end, is_constant_string, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;
use crate::words::would_glue;

/// Puts the constant side of "==" and "===" comparisons first:
/// "$a === null" -> "null === $a".
pub struct YodaStyle;

impl Fixer for YodaStyle {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/YodaStyleFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "equal", "identical" and "less_and_greater": true puts the constant
    /// first, false the variable, null leaves the comparisons alone;
    /// "always_move_variable" also moves variables that are expressions.
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let mode = |key: &str, default: Mode| match config.get(key) {
            Some(Value::Null) => Mode::Leave,
            Some(Value::Bool(true)) => Mode::Yoda,
            Some(Value::Bool(false)) => Mode::NonYoda,
            _ => default,
        };
        let options = Options {
            equal: mode("equal", DEFAULT.equal),
            identical: mode("identical", DEFAULT.identical),
            less_and_greater: mode("less_and_greater", DEFAULT.less_and_greater),
            always_move_variable: config
                .get("always_move_variable")
                .and_then(Value::as_bool)
                .unwrap_or(DEFAULT.always_move_variable),
        };
        with_options(YodaStyle, options, fix_comparisons)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_comparisons(&DEFAULT, s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The variable goes first.
    NonYoda,
    Leave,
    /// The constant goes first.
    Yoda,
}

#[derive(Clone, Copy)]
struct Options {
    equal: Mode,
    identical: Mode,
    less_and_greater: Mode,
    always_move_variable: bool,
}

/// PHP-CS-Fixer's defaults.
const DEFAULT: Options = Options {
    equal: Mode::Yoda,
    identical: Mode::Yoda,
    less_and_greater: Mode::Leave,
    always_move_variable: false,
};

/// Whether the operator at i puts the constant first, None when it is no
/// comparison to fix.
fn wants_yoda(o: &Options, s: &Stream, i: usize) -> Option<bool> {
    let mode = if s.is_any_punct(Some(i), &[b"==", b"!=", b"<>"]) {
        o.equal
    } else if s.is_any_punct(Some(i), &[b"===", b"!=="]) {
        o.identical
    } else if s.is_any_punct(Some(i), &[b"<", b">", b"<=", b">="]) {
        o.less_and_greater
    } else {
        return None;
    };
    (mode != Mode::Leave).then_some(mode == Mode::Yoda)
}

/// Goes on left of a comparison once it is swapped.
fn fix_comparisons(o: &Options, s: &mut Stream) -> bool {
    let mut changed = false;
    let mut i = s.len();
    while i > 2 {
        i -= 1;
        if let Some(yoda) = wants_yoda(o, s, i)
            && let Some((left, right)) = sides(o, s, i, yoda)
        {
            swap(o, s, left, i, right);
            changed = true;
            i = left.0;
        }
    }
    changed
}

type Side = (usize, usize);

fn swap(o: &Options, s: &mut Stream, left: Side, operator: usize, right: Side) {
    let mut tokens = fixed_side(o, s, right);
    let mut middle = s.tokens()[left.1 + 1..right.0].to_vec();
    let mirrored: &[u8] = match s.at(operator).value.as_slice() {
        b"<" => b">",
        b">" => b"<",
        b"<=" => b">=",
        b">=" => b"<=",
        other => other,
    };
    middle[operator - left.1 - 1].value = mirrored.into();
    tokens.extend(middle);
    tokens.extend(fixed_side(o, s, left));
    let first = &tokens[0].value;
    let last = &tokens[tokens.len() - 1].value;
    let glues_before = left.0 > 0 && would_glue(&s.at(left.0 - 1).value, first);
    let glues_after = right.1 + 1 < s.len() && would_glue(last, &s.at(right.1 + 1).value);
    if glues_after {
        tokens.push(space());
    }
    if glues_before {
        tokens.insert(0, space());
    }
    s.replace_range(left.0, right.1, tokens);
}

/// The tokens of a side, with the comparisons in it fixed.
fn fixed_side(o: &Options, s: &Stream, (start, end): Side) -> Vec<Token> {
    let mut tokens = vec![Token::new(Kind::OpenTag, b"<?php"), space()];
    tokens.extend_from_slice(&s.tokens()[start..=end]);
    let mut side = Stream::new(tokens);
    fix_comparisons(o, &mut side);
    side.tokens()[2..].to_vec()
}

/// The sides of the comparison at i, when only the one that has to move is a
/// variable.
fn sides(o: &Options, s: &Stream, i: usize, yoda: bool) -> Option<(Side, Side)> {
    let right = (s.next_meaningful(i)?, side_end(s, i)?);
    if right.1 < right.0 {
        return None;
    }
    const ASSIGNMENTS: &[&[u8]] = &[
        b"=", b"&=", b".=", b"/=", b"-=", b"%=", b"*=", b"|=", b"+=", b"**=", b"<<=", b">>=",
        b"^=", b"??=",
    ];
    if !yoda && s.is_any_punct(s.next_meaningful(right.1), ASSIGNMENTS) {
        return None;
    }
    let left = (side_start(s, i)?, s.prev_meaningful(i)?);
    if left.1 < left.0 || has_list(s, left) || has_list(s, right) {
        return None;
    }
    let strict = o.always_move_variable;
    let mut left_variable = is_variable(s, left, strict);
    let mut right_variable = is_variable(s, right, strict);
    if left_variable == right_variable {
        return None;
    }
    if !strict {
        left_variable &= !is_group(s, left.0);
        right_variable &= !is_group(s, right.0);
    }
    let is_fixable = if yoda { left_variable } else { right_variable };
    (is_fixable && !is_cut(s, left, right)).then_some((left, right))
}

/// A side stopped in the middle of an expression or took a part of a statement.
fn is_cut(s: &Stream, left: Side, right: Side) -> bool {
    const STATEMENTS: &[&[u8]] = &[
        b"if", b"elseif", b"else", b"for", b"foreach", b"while", b"do", b"declare",
    ];
    if s.is_any_keyword(Some(left.0), STATEMENTS)
        || s.is_any_punct(Some(left.0), &[b"->", b"?->", b"::"])
        || is_binary_operator(s, left.0)
        || s.prev_meaningful(left.0)
            .is_some_and(|p| s.is_punct(Some(p), b":") && s.is_return_type_colon(p))
    {
        return true;
    }
    // "fn () => 1" and "function (): int {}" end at the "=>" and the ":"
    let mut i = right.0;
    while i <= right.1 {
        if s.is_any_keyword(Some(i), &[b"fn", b"function"]) {
            return !s.is_punct(Some(right.1), b"}");
        }
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    false
}

/// A "(" that groups: not a cast and not around "new".
fn is_group(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"(") && !s.is_cast_paren(i) && !opens_instantiation(s, i)
}

fn binds_weaker(s: &Stream, i: usize) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"&&", b"||", b"=>", b"??", b"&", b"|", b"^", b"?", b":", b",", b";", b"=", b"&=", b".=",
        b"...", b"/=", b"-=", b"%=", b"*=", b"|=", b"+=", b"**=", b"<<=", b">>=", b"^=", b"??=",
    ];
    const KEYWORDS: &[&[u8]] = &[
        b"case",
        b"echo",
        b"goto",
        b"and",
        b"or",
        b"xor",
        b"print",
        b"return",
        b"throw",
        b"require",
        b"require_once",
        b"include",
        b"include_once",
    ];
    let t = s.at(i);
    t.kind == Kind::OpenTag
        || s.is_any_punct(Some(i), OPERATORS)
        || s.is_any_keyword(Some(i), KEYWORDS)
        || (t.kind == Kind::Keyword
            && t.value.len() >= 5
            && t.value[..5].eq_ignore_ascii_case(b"yield"))
}

/// YodaStyleFixer::findComparisonEnd
fn side_end(s: &Stream, operator: usize) -> Option<usize> {
    let mut i = operator + 1;
    while i < s.len() && !binds_weaker(s, i) {
        if let Some(end) = block_end(s, i) {
            i = end + 1;
        } else if closes_block(s, i) {
            break;
        } else {
            i += 1;
        }
    }
    let mut prev = s.prev_meaningful(i)?;
    // PHP lexes the line break after a close tag as a part of it
    if s.kind(prev) == Kind::InlineHtml
        && s.kind(prev - 1) == Kind::CloseTag
        && matches!(s.at(prev).value.as_slice(), b"\n" | b"\r\n")
    {
        prev -= 1;
    }
    if s.kind(prev) == Kind::CloseTag {
        return s.prev_meaningful(prev);
    }
    Some(prev)
}

/// YodaStyleFixer::findComparisonStart
fn side_start(s: &Stream, operator: usize) -> Option<usize> {
    let mut i = operator;
    let mut has_other = false;
    while i > 0 {
        let j = i - 1;
        if s.at(j).is_trivia() {
            i = j;
            continue;
        }
        if binds_weaker(s, j) || block_end(s, j).is_some() {
            break;
        }
        if !closes_block(s, j) {
            has_other = true;
            i = j;
            continue;
        }
        if has_other && s.is_punct(Some(j), b"}") && !is_dynamic_brace_close(s, j) {
            break;
        }
        i = if s.kind(j) == Kind::AttributeEnd {
            s.attribute_start_of(j)?
        } else {
            s.match_backward(j)?
        };
    }
    (i..s.len()).find(|&j| !s.at(j).is_trivia())
}

fn closes_block(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::AttributeEnd || s.is_any_punct(Some(i), &[b")", b"]", b"}"])
}

fn has_list(s: &Stream, (start, end): Side) -> bool {
    (start..=end).any(|i| s.is_keyword(Some(i), b"list") || opens_destructuring(s, i))
}

fn opens_destructuring(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"[") || s.is_offset_open(i) {
        return false;
    }
    let after = s.match_forward(i).and_then(|end| s.next_meaningful(end));
    let prev = s.prev_meaningful(i);
    s.is_punct(after, b"=")
        || s.is_keyword(prev, b"as")
        || (s.is_punct(prev, b"=>") && is_in_foreach_head(s, i))
}

fn is_in_foreach_head(s: &Stream, i: usize) -> bool {
    let mut i = i;
    while i > 0 {
        i -= 1;
        if s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
            i = s.match_backward(i).unwrap_or(i);
        } else if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            return s.is_keyword(s.prev_meaningful(i), b"foreach");
        }
    }
    false
}

/// YodaStyleFixer::isVariable; strict is always_move_variable.
fn is_variable(s: &Stream, (start, end): Side, strict: bool) -> bool {
    let is_one_token = |i: usize| i == end && !s.at(i).is_shell_exec() && !s.at(i).starts_heredoc();
    if is_one_token(start) {
        return s.kind(start) == Kind::Variable;
    }
    if is_group(s, start) {
        return true;
    }
    let is_expression = |i: usize| {
        (s.is_punct(Some(i), b"(") && s.is_cast_paren(i))
            || s.is_keyword(Some(i), b"instanceof")
            || s.is_punct(Some(i), b"!")
            || is_binary(s, i)
    };
    if strict && (start..=end).any(is_expression) {
        return false;
    }
    let opens_index = |i: usize| s.is_any_punct(Some(i), &[b"[", b"{"]);
    let is_arrow = |i: usize| s.is_any_punct(Some(i), &[b"->", b"?->"]);
    let mut i = start;
    let mut is_member = false;
    while i <= end {
        let kind = s.kind(i);
        if is_one_token(i) {
            // "class" of "$a->b::class" is no name for PHP-CS-Fixer
            let is_class_constant = s.at(i).value.eq_ignore_ascii_case(b"class")
                && s.is_punct(s.prev_meaningful(i), b"::");
            return kind
                == if is_member && !is_class_constant {
                    Kind::Ident
                } else {
                    Kind::Variable
                };
        }
        let Some(next) = s.next_meaningful(i) else {
            break;
        };
        let is_name = kind == Kind::Ident;
        let step = if is_name && s.is_punct(Some(next), b"::") {
            s.next_meaningful(next)
        } else if (s.is_punct(Some(i), b"\\") && s.kind(next) == Kind::Ident)
            || (is_name && s.is_punct(Some(next), b"\\"))
        {
            Some(next)
        } else if (is_name || kind == Kind::Variable) && is_arrow(next) {
            is_member = true;
            s.next_meaningful(next)
        } else {
            let is_indexed = opens_index(next)
                && if is_member {
                    is_name
                } else {
                    kind == Kind::Variable
                };
            // "$a(...)" or "$a->b(...)"
            if strict
                && !is_indexed
                && (is_name || kind == Kind::Variable)
                && s.is_punct(Some(next), b"(")
            {
                return false;
            }
            let open = if is_indexed {
                next
            } else if is_member && s.is_punct(Some(i), b"{") {
                i
            } else {
                break;
            };
            let Some(close) = s.match_forward(open) else {
                return false;
            };
            if close == end {
                return true;
            }
            let after = s.next_meaningful(close);
            if !after.is_some_and(|a| is_arrow(a) || (is_indexed && opens_index(a))) {
                return false;
            }
            is_member = true;
            after.and_then(|a| s.next_meaningful(a))
        };
        let Some(step) = step else {
            break;
        };
        i = step;
    }
    !is_constant(s, start, end)
}

/// YodaStyleFixer::isConstant
fn is_constant(s: &Stream, start: usize, end: usize) -> bool {
    let mut tokens = (start..=end).filter(|&i| !s.at(i).is_trivia());
    let Some(mut first) = tokens.next() else {
        return true;
    };
    if s.is_keyword(Some(first), b"array")
        || (s.is_punct(Some(first), b"[") && !s.is_offset_open(first))
    {
        return tokens.all(|i| s.is_any_punct(Some(i), &[b"(", b")", b"]"]));
    }
    if s.is_punct(Some(first), b"-") {
        match tokens.next() {
            None => return true,
            Some(i) if s.kind(i) != Kind::Number => return false,
            Some(i) => first = i,
        }
    }
    let t = s.at(first);
    let is_value = t.kind == Kind::Number
        || is_constant_string(t)
        || (t.kind == Kind::Ident && matches!(t.value.as_slice(), b"true" | b"false" | b"null"));
    is_value && tokens.next().is_none()
}

/// TokensAnalyzer::isBinaryOperator as always_move_variable checks it.
fn is_binary(s: &Stream, i: usize) -> bool {
    match s.kind(i) {
        Kind::Keyword => s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]),
        Kind::Punct => match s.at(i).value.as_slice() {
            b"+" | b"-" | b"&" => !is_predecessor(s, i),
            b"=" | b"*" | b"/" | b"%" | b"<" | b">" | b"|" | b"^" | b"." | b"**" | b"<<"
            | b">>" | b"==" | b"!=" | b"<>" | b"===" | b"!==" | b"<=" | b">=" | b"<=>" | b"&&"
            | b"||" | b"??" | b"+=" | b"-=" | b"*=" | b"/=" | b".=" | b"%=" | b"**=" | b"&="
            | b"|=" | b"^=" | b"<<=" | b">>=" | b"??=" => true,
            _ => false,
        },
        _ => false,
    }
}
