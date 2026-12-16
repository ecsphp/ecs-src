use super::binary_operator_spaces::is_binary_operator;
use super::no_whitespace_before_comma_in_array::{is_construct, opens_instantiation};
use super::unary_operator_spaces::is_successor;
use crate::calls::{block_end, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

const KEYWORDS: &[&[u8]] = &[
    b"break",
    b"clone",
    b"continue",
    b"echo",
    b"print",
    b"return",
    b"case",
    b"yield",
];

/// Drops the parentheses around the whole operand of break, clone, continue,
/// echo, print, return, case and yield: "return ($a);" -> "return $a;".
pub struct NoUnneededControlParentheses;

impl Fixer for NoUnneededControlParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoUnneededControlParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        30
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 1;
        while i < s.len() {
            if s.is_punct(Some(i), b"(")
                && let Some(keyword) = s
                    .prev_meaningful(i)
                    .filter(|&p| s.is_any_keyword(Some(p), KEYWORDS))
                && fix_pair(s, keyword, i)
            {
                // looks again at what took the place of the "("
                changed = true;
            } else {
                i += 1;
            }
        }
        changed
    }
}

fn fix_pair(s: &mut Stream, keyword: usize, open: usize) -> bool {
    let Some(close) = s.match_forward(open).filter(|_| !s.is_cast_paren(open)) else {
        return false;
    };
    let Some(after) = s.next_meaningful(close) else {
        return false;
    };
    if s.next_meaningful(open) == Some(close) || changes_operand(s, keyword, open, close) {
        return false;
    }
    let is_clone = s.is_keyword(Some(keyword), b"clone");
    let is_unneeded = if is_clone {
        wraps_clone_operand(s, keyword, open, close, after)
    } else {
        ends_construct(s, keyword, after)
            || (count_instanceof(s, open, close) != 1
                && !has_operation(s, open, close)
                && is_followed_by_operator(s, keyword, open, after))
    };
    if !is_unneeded {
        return false;
    }
    let is_label = s.is_punct(Some(after), b":") && s.is_keyword(Some(keyword), b"case");
    let is_tight = is_access(s, after)
        || s.is_punct(Some(after), b",")
        || ends_statement(s, after)
        || closes_block(s, after)
        || is_label;
    remove_parenthesis(s, close, !is_tight);
    remove_parenthesis(s, open, true);
    true
}

/// "print ($a and $b)" without the parentheses is "(print $a) and $b". The same
/// goes for yield.
fn changes_operand(s: &Stream, keyword: usize, open: usize, close: usize) -> bool {
    if !s.is_any_keyword(Some(keyword), &[b"print", b"yield"]) {
        return false;
    }
    let mut i = open + 1;
    while i < close {
        if s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]) {
            return true;
        }
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    false
}

fn count_instanceof(s: &Stream, open: usize, close: usize) -> usize {
    (open..close)
        .filter(|&i| s.is_keyword(Some(i), b"instanceof"))
        .count()
}

/// The keyword and what is between it and the token at after are a whole
/// statement, case label or list element.
fn ends_construct(s: &Stream, keyword: usize, after: usize) -> bool {
    if s.is_keyword(Some(keyword), b"case") {
        return s.is_any_punct(Some(after), &[b":", b";"]);
    }
    ends_statement(s, after)
        || (s.is_any_keyword(Some(keyword), &[b"print", b"yield"])
            && s.prev_meaningful(keyword)
                .is_some_and(|before| encloses_element(s, before, after)))
}

/// "return ($a) + 1;", "return ($a)->b;"
fn is_followed_by_operator(s: &Stream, keyword: usize, open: usize, after: usize) -> bool {
    if !is_access(s, after) {
        return is_binary_operator(s, after);
    }
    // "1[0]" and "1->a" are no valid code
    if s.next_meaningful(open)
        .is_some_and(|i| s.kind(i) == Kind::Number)
    {
        return false;
    }
    let mut end = after_access(s, after);
    if let Some(i) = end.filter(|&i| is_successor(s, i)) {
        end = s.next_meaningful(i);
    }
    end.is_some_and(|end| ends_construct(s, keyword, end) || is_binary_operator(s, end))
}

fn wraps_clone_operand(s: &Stream, clone: usize, open: usize, close: usize, after: usize) -> bool {
    let Some(before) = s.prev_meaningful(clone) else {
        return false;
    };
    let is_whole = if s.is_punct(Some(before), b"?") {
        s.is_punct(Some(after), b":") || wraps_variable(s, open, close)
    } else {
        (ends_statement(s, after)
            && (s.is_punct(Some(before), b"=") || starts_statement(s, before)))
            || (is_fn_arrow(s, before)
                && (ends_statement(s, after) || s.is_punct(Some(after), b",")))
            || is_for_element(s, before, after)
            || encloses_element(s, before, after)
    };
    let first = s
        .next_meaningful(open)
        .filter(|&first| s.is_keyword(Some(first), b"new"));
    is_whole && !has_operation(s, first.unwrap_or(open), close)
}

/// "($a)" or "(($a))"
fn wraps_variable(s: &Stream, open: usize, close: usize) -> bool {
    let mut tokens = (open + 1..close)
        .filter(|&i| !s.at(i).is_trivia())
        .skip_while(|&i| s.is_punct(Some(i), b"("));
    tokens.next().is_some_and(|i| s.kind(i) == Kind::Variable)
        && tokens.all(|i| s.is_punct(Some(i), b")"))
}

/// The "=>" of an arrow function, with a plain return type at most.
fn is_fn_arrow(s: &Stream, i: usize) -> bool {
    let is_type = |j: usize| s.kind(j) == Kind::Ident || s.is_any_punct(Some(j), &[b"|", b"&"]);
    let mut prev = s.prev_meaningful(i).filter(|_| s.is_punct(Some(i), b"=>"));
    if prev.is_some_and(|p| s.kind(p) == Kind::Ident) {
        while let Some(p) = prev.filter(|&p| is_type(p)) {
            prev = s.prev_meaningful(p);
        }
        prev = prev
            .filter(|&p| s.is_punct(Some(p), b":"))
            .and_then(|p| s.prev_meaningful(p));
    }
    let mut before = prev
        .filter(|&p| s.is_punct(Some(p), b")"))
        .and_then(|p| s.match_backward(p))
        .and_then(|open| s.prev_meaningful(open));
    if let Some(reference) = before.filter(|&p| s.is_punct(Some(p), b"&")) {
        before = s.prev_meaningful(reference);
    }
    s.is_keyword(before, b"fn")
}

/// The first or last expression of "for (X; Y; Z)".
fn is_for_element(s: &Stream, before: usize, after: usize) -> bool {
    let open = if s.is_punct(Some(before), b"(") && s.is_punct(Some(after), b";") {
        Some(before)
    } else if s.is_punct(Some(before), b";") && s.is_punct(Some(after), b")") {
        s.match_backward(after)
    } else {
        None
    };
    s.is_keyword(open.and_then(|open| s.prev_meaningful(open)), b"for")
}

fn encloses_element(s: &Stream, before: usize, after: usize) -> bool {
    (s.is_punct(Some(before), b",") || opens_block(s, before))
        && (s.is_punct(Some(after), b",") || closes_block(s, after))
}

fn opens_block(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"[")
        || (s.is_punct(Some(i), b"(") && !s.is_cast_paren(i) && !opens_instantiation(s, i))
        || (s.is_punct(Some(i), b"{") && !is_name_brace(s, i))
}

fn closes_block(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b")", b"]", b"}"])
        && s.match_backward(i).is_some_and(|open| opens_block(s, open))
}

/// The "{" of a group import or of "Foo::{$name};".
fn is_name_brace(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    s.is_punct(prev, b"\\")
        || (s.is_punct(prev, b"::")
            && s.match_forward(i)
                .and_then(|end| s.next_meaningful(end))
                .is_some_and(|n| ends_statement(s, n) || s.is_punct(Some(n), b"::")))
}

/// The "{" of "$a->{$name}" or "${$name}".
fn is_dynamic_brace(s: &Stream, i: usize) -> bool {
    s.is_any_punct(i.checked_sub(1), &[b"->", b"?->"])
        || s.prev_meaningful(i)
            .is_some_and(|p| s.at(p).is(Kind::Variable, b"$"))
}

fn ends_statement(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b";") || s.kind(i) == Kind::CloseTag
}

/// A statement or the operand of a statement keyword follows the token at i.
fn starts_statement(s: &Stream, i: usize) -> bool {
    const OPERAND_KEYWORDS: &[&[u8]] = &[
        b"echo",
        b"print",
        b"return",
        b"throw",
        b"break",
        b"continue",
        b"require",
        b"require_once",
        b"include",
        b"include_once",
    ];
    let t = s.at(i);
    let is_plain = |open: usize| !is_dynamic_brace(s, open) && !is_name_brace(s, open);
    match t.kind {
        Kind::OpenTag => true,
        Kind::Keyword => {
            s.is_any_keyword(Some(i), OPERAND_KEYWORDS)
                || t.value.to_ascii_lowercase().starts_with(b"yield")
        }
        Kind::Punct => match t.value.as_slice() {
            b";" => true,
            b"{" => is_plain(i),
            b"}" => s
                .match_backward(i)
                .is_some_and(|open| is_plain(open) && !is_dynamic_element(s, open)),
            _ => false,
        },
        _ => false,
    }
}

/// NoUnneededControlParenthesesFixer::closeCurlyBelongsToDynamicElement
fn is_dynamic_element(s: &Stream, open: usize) -> bool {
    let Some(prev) = s.prev_meaningful(open) else {
        return false;
    };
    if s.is_punct(Some(prev), b"::") {
        return true;
    }
    s.is_punct(Some(prev), b":")
        && (0..prev)
            .rev()
            .find(|&i| s.is_punct(Some(i), b"?") || s.is_keyword(Some(i), b"case"))
            .is_none_or(|i| s.is_punct(Some(i), b"?"))
}

fn is_access(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"[", b"->", b"?->"])
}

/// The first token after the members, offsets and calls from i on.
fn after_access(s: &Stream, i: usize) -> Option<usize> {
    let mut i = i;
    loop {
        if opens_block(s, i) {
            i = s.match_forward(i)?;
        } else if !(s.is_any_punct(Some(i), &[b"->", b"?->", b"::"])
            || s.kind(i) == Kind::Variable
            || (s.kind(i) == Kind::Ident && !is_construct(s, i) && !is_class_constant(s, i)))
        {
            return Some(i);
        }
        i = s.next_meaningful(i)?;
    }
}

/// The "class" of "Foo::class".
fn is_class_constant(s: &Stream, i: usize) -> bool {
    s.at(i).value.eq_ignore_ascii_case(b"class") && s.is_punct(s.prev_meaningful(i), b"::")
}

/// Something between start and end is no part of a plain operand. The content
/// of brackets does not count.
fn has_operation(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start;
    loop {
        let Some(next) = s.next_meaningful(i) else {
            return true;
        };
        i = next;
        if i == end {
            return false;
        }
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            let Some(close) = s.match_forward(i).filter(|_| !s.is_cast_paren(i)) else {
                return true;
            };
            i = close;
        } else if !is_operand_part(s, i) {
            return true;
        }
    }
}

fn is_operand_part(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    match t.kind {
        Kind::Ident => !is_class_constant(s, i) && is_plain_name(s, i),
        Kind::Variable | Kind::Number => true,
        Kind::String => t.is_literal() && !t.starts_heredoc() && !t.is_shell_exec(),
        Kind::Punct => s.is_any_punct(Some(i), &[b"::", b"\\", b"->", b"?->"]),
        _ => s.is_keyword(Some(i), b"static"),
    }
}

fn is_plain_name(s: &Stream, i: usize) -> bool {
    let word = s.at(i).value.to_ascii_lowercase();
    if s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::", b"\\"]) {
        return true;
    }
    if s.is_punct(s.next_meaningful(i), b"\\") {
        return word != b"namespace";
    }
    !matches!(
        word.as_slice(),
        b"eval" | b"exit" | b"die" | b"__property__"
    )
}

fn remove_parenthesis(s: &mut Stream, i: usize, needs_space: bool) {
    if needs_space && !s.at(i - 1).is_trivia() && !s.at(i + 1).is_trivia() {
        s.set(i, space());
    } else {
        s.remove_and_merge_space(i);
    }
}
