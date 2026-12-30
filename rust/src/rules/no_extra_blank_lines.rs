use super::no_whitespace_before_comma_in_array::{
    Square, is_dynamic_brace, opens_instantiation, square_kinds,
};
use super::operator_linebreak::case_colons;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Keeps at most one blank line in a row.
pub struct NoExtraBlankLines;

impl Fixer for NoExtraBlankLines {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoExtraBlankLinesFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    /// "tokens": where blank lines go, of "extra" (the default), "throw",
    /// "return", "break", "continue", "switch", "use", "use_trait",
    /// "attribute", "curly_brace_block", "parenthesis_brace_block" and
    /// "square_brace_block".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let Some(tokens) = config.get("tokens").and_then(Value::as_strings) else {
            return Some(Box::new(NoExtraBlankLines));
        };
        let tokens: Vec<String> = tokens.into_iter().map(str::to_owned).collect();
        with_options(NoExtraBlankLines, tokens, |tokens, s| {
            fix_with(&|name| tokens.iter().any(|t| t == name), s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_extra(s)
    }
}

fn fix_with(enabled: &dyn Fn(&str) -> bool, s: &mut Stream) -> bool {
    let mut changed = false;
    for keyword in ["throw", "return", "break", "continue", "switch"] {
        if enabled(keyword) {
            changed |= fix_after_keyword(s, keyword.as_bytes());
        }
    }
    if enabled("use") {
        changed |= fix_uses(s, false);
    }
    if enabled("use_trait") {
        changed |= fix_uses(s, true);
    }
    if enabled("attribute") {
        for i in 0..s.len() {
            if s.kind(i) == Kind::AttributeEnd {
                changed |= fix_after(s, i);
            }
        }
    }
    changed |= fix_blocks(
        s,
        enabled("curly_brace_block"),
        enabled("parenthesis_brace_block"),
        enabled("square_brace_block"),
    );
    if enabled("extra") {
        changed |= fix_extra(s);
    }
    changed
}

fn fix_extra(s: &mut Stream) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if s.kind(i) != Kind::Whitespace {
            continue;
        }
        // the removal of an import can leave two in a row
        if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
            let merged = [s.at(i).value.as_slice(), &s.at(i + 1).value].concat();
            s.set_value(i, merged);
            s.remove_at(i + 1);
        }
        let v = &s.at(i).value;
        let lines: Vec<&[u8]> = v.split_inclusive(|&c| c == b'\n').collect();
        if lines.len() < 3 {
            continue;
        }
        let last = lines[lines.len() - 1];
        let kept = last.iter().rposition(|c| !matches!(c, b'\n' | b'\r'));
        let v = [lines[0], lines[1], &last[..kept.map_or(0, |end| end + 1)]].concat();
        if v != s.at(i).value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

/// Blank lines after the statements of the keyword; a "throw" only when it
/// starts a statement.
fn fix_after_keyword(s: &mut Stream, keyword: &[u8]) -> bool {
    let colons = if keyword == b"throw" {
        case_colons(s)
    } else {
        Vec::new()
    };
    let mut changed = false;
    for i in 0..s.len() {
        if !s.is_keyword(Some(i), keyword) {
            continue;
        }
        if keyword == b"throw" && !starts_statement(s, i, &colons) {
            continue;
        }
        changed |= fix_after(s, i);
    }
    changed
}

fn starts_statement(s: &Stream, i: usize, case_colons: &[usize]) -> bool {
    let Some(p) = s.prev_non_whitespace(i) else {
        return true;
    };
    if s.kind(p) == Kind::OpenTag || s.is_any_punct(Some(p), &[b";", b"{", b"}"]) {
        return true;
    }
    s.is_punct(Some(p), b":") && (case_colons.contains(&p) || opens_switch_body(s, p))
}

/// The ":" of "switch (...):".
fn opens_switch_body(s: &Stream, colon: usize) -> bool {
    let open = s
        .prev_meaningful(colon)
        .filter(|&close| s.is_punct(Some(close), b")"))
        .and_then(|close| s.match_backward(close));
    open.is_some_and(|open| s.is_keyword(s.prev_meaningful(open), b"switch"))
}

/// Blank lines after the line of i, unless a closure, an anonymous class or
/// an array opens before i on that line.
fn fix_after(s: &mut Stream, i: usize) -> bool {
    for j in (1..i).rev() {
        let t = s.at(j);
        if s.is_keyword(Some(j), b"function") && is_closure(s, j) {
            return false;
        }
        if s.is_keyword(Some(j), b"class") && s.is_keyword(s.prev_non_whitespace(j), b"new") {
            return false;
        }
        if s.is_punct(Some(j), b"[") && !s.is_offset_open(j) {
            return false;
        }
        if t.kind == Kind::Whitespace && t.has_newline() {
            break;
        }
    }
    remove_after(s, i)
}

/// "function (" or "function &(", only whitespace between.
fn is_closure(s: &Stream, function: usize) -> bool {
    let mut next = s.next_non_whitespace(function);
    if s.is_punct(next, b"&") {
        next = next.and_then(|reference| s.next_non_whitespace(reference));
    }
    s.is_punct(next, b"(")
}

/// Turns the line breaks after the line of i into one, unless the line ends
/// in a "}" or in a token of many lines.
fn remove_after(s: &mut Stream, i: usize) -> bool {
    let mut depth = 0;
    let mut end = None;
    for j in i..s.len() {
        if s.is_punct(Some(j), b"(") {
            depth += 1;
            continue;
        }
        if s.is_punct(Some(j), b")") {
            depth -= 1;
            if depth < 0 {
                return false;
            }
            continue;
        }
        let closes_plain = s.is_punct(Some(j), b"}")
            && s.match_backward(j)
                .is_none_or(|open| is_plain_brace(s, open));
        if s.at(j).value.contains(&b'\n') || closes_plain {
            end = Some(j);
            break;
        }
    }
    let Some(end) = end else {
        return false;
    };
    let mut changed = false;
    let mut j = end;
    while j < s.len() && s.kind(j) == Kind::Whitespace {
        let v = &s.at(j).value;
        if s.at(j).has_newline() {
            let last = v.iter().rposition(|&c| c == b'\n').map_or(0, |n| n + 1);
            let fixed = [b"\n", &v[last..]].concat();
            if &fixed != v {
                s.set_value(j, fixed);
                changed = true;
            }
        }
        j += 1;
    }
    changed
}

/// Blank lines between imports, or between trait uses.
fn fix_uses(s: &mut Stream, of_traits: bool) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        if !s.is_keyword(Some(i), b"use") || !is_wanted_use(s, i, of_traits) {
            continue;
        }
        let semicolon = (i + 1..s.len())
            .take_while(|&j| s.kind(j) != Kind::CloseTag)
            .find(|&j| s.is_punct(Some(j), b";"));
        let Some(semicolon) = semicolon else {
            continue;
        };
        let Some(next) = s.next_meaningful(semicolon) else {
            continue;
        };
        if !s.is_keyword(Some(next), b"use") || !is_wanted_use(s, next, of_traits) {
            continue;
        }
        let has_newline =
            (i + 1..next).any(|j| s.kind(j) == Kind::Whitespace && s.at(j).has_newline());
        if has_newline {
            changed |= remove_after(s, semicolon);
        }
    }
    changed
}

fn is_wanted_use(s: &Stream, i: usize, of_traits: bool) -> bool {
    !s.is_punct(s.next_non_whitespace(i), b"(") && is_in_class_body(s, i) == of_traits
}

/// i is right in the body of a class, interface, trait or enum.
fn is_in_class_body(s: &Stream, i: usize) -> bool {
    let mut open = Vec::new();
    for j in 0..i {
        if s.is_punct(Some(j), b"{") {
            open.push(j);
        } else if s.is_punct(Some(j), b"}") {
            open.pop();
        }
    }
    open.last().is_some_and(|&brace| opens_class_body(s, brace))
}

/// Like blink's classifyBrace: the first keyword before the "{", over
/// parentheses, names a class-like.
fn opens_class_body(s: &Stream, brace: usize) -> bool {
    if let Some(p) = s.prev_meaningful(brace)
        && (s.at(p).is(Kind::Variable, b"$") || s.is_any_punct(Some(p), &[b"->", b"?->", b"::"]))
    {
        return false;
    }
    let mut j = brace;
    while j > 0 {
        j -= 1;
        let t = s.at(j);
        if t.is_trivia() {
            continue;
        }
        if s.is_punct(Some(j), b")") {
            let Some(open) = s.match_backward(j) else {
                return false;
            };
            j = open;
            continue;
        }
        if s.is_any_punct(Some(j), &[b";", b"{", b"}"]) {
            return false;
        }
        if t.kind == Kind::Keyword {
            let keyword = t.value.to_ascii_lowercase();
            if matches!(
                keyword.as_slice(),
                b"class" | b"interface" | b"trait" | b"enum"
            ) {
                return true;
            }
            if matches!(
                keyword.as_slice(),
                b"function"
                    | b"if"
                    | b"elseif"
                    | b"else"
                    | b"for"
                    | b"foreach"
                    | b"while"
                    | b"do"
                    | b"switch"
                    | b"try"
                    | b"catch"
                    | b"finally"
                    | b"match"
            ) {
                return false;
            }
        }
    }
    false
}

/// Blank lines after the opener and before the closer of the enabled blocks.
fn fix_blocks(s: &mut Stream, curly: bool, parenthesis: bool, square: bool) -> bool {
    if !curly && !parenthesis && !square {
        return false;
    }
    let squares = if square { square_kinds(s) } else { Vec::new() };
    let mut changed = false;
    for index in (1..s.len()).rev() {
        let is_block = (curly && s.is_punct(Some(index), b"{") && is_plain_brace(s, index))
            || (parenthesis && s.is_punct(Some(index), b"(") && !opens_instantiation(s, index))
            || (square && s.is_punct(Some(index), b"[") && squares[index] == Square::Array);
        if !is_block {
            continue;
        }
        let Some(end) = s.match_forward(index) else {
            continue;
        };
        if s.is_punct(Some(index), b"(") && is_dnf_group(s, index, end) {
            continue;
        }
        if let Some(i) = (index..end).rev().find(|&i| s.at(i).value.contains(&b'\n')) {
            changed |= remove_after(s, i);
            changed |= remove_after(s, index);
        }
    }
    changed
}

/// The "(" of "(A&B)" next to a "|".
fn is_dnf_group(s: &Stream, open: usize, close: usize) -> bool {
    if !s.is_punct(s.prev_meaningful(open), b"|") && !s.is_punct(s.next_meaningful(close), b"|") {
        return false;
    }
    let mut has_intersection = false;
    for k in open + 1..close {
        let t = s.at(k);
        if s.is_punct(Some(k), b"&") {
            has_intersection = true;
        } else if !(t.kind == Kind::Whitespace
            || t.kind == Kind::Ident
            || (t.kind == Kind::Keyword && t.names_native_type())
            || s.is_punct(Some(k), b"\\"))
        {
            return false;
        }
    }
    has_intersection
}

/// A "{" that stays a brace in PHP-CS-Fixer: no dynamic access, group
/// import, dynamic class constant or property hook.
fn is_plain_brace(s: &Stream, i: usize) -> bool {
    if is_dynamic_brace(s, i) {
        return false;
    }
    let p = s.prev_meaningful(i);
    if s.is_punct(p, b"\\") {
        return false;
    }
    if s.is_punct(p, b"::")
        && let Some(end) = s.match_forward(i)
    {
        let n = s.next_meaningful(end);
        if s.is_any_punct(n, &[b";", b"::"]) || n.is_some_and(|n| s.kind(n) == Kind::CloseTag) {
            return false;
        }
    }
    !is_hook_brace(s, i)
}

fn is_hook_brace(s: &Stream, i: usize) -> bool {
    let mut n = s.next_meaningful(i);
    while let Some(start) = n.filter(|&n| s.kind(n) == Kind::AttributeStart) {
        n = s
            .attribute_end(start)
            .and_then(|end| s.next_meaningful(end));
    }
    let Some(n) = n.filter(|&n| s.kind(n) == Kind::Ident) else {
        return false;
    };
    if !matches!(
        s.at(n).value.to_ascii_lowercase().as_slice(),
        b"get" | b"set"
    ) {
        return false;
    }
    let after = s.next_meaningful(n);
    if s.is_any_punct(after, &[b"{", b";", b"=>"]) {
        return true;
    }
    if !s.is_punct(after, b"(") {
        return false;
    }
    let a = after
        .and_then(|open| s.match_forward(open))
        .and_then(|close| s.next_meaningful(close));
    s.is_any_punct(a, &[b"{", b"=>"])
}
