use std::collections::{HashMap, HashSet};

use crate::conditions::is_assignment;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::statements::{block_end, is_ternary_mark, line_breaks, with_joined_space};
use crate::stream::Stream;
use crate::token::Kind;

/// Separates initializations, other assignments and calls on different targets
/// by a blank line: "$a = new A();" and "$a->run();" get one between them.
#[derive(Default)]
pub struct BlankLineBetweenStatementGroups {}

impl Fixer for BlankLineBetweenStatementGroups {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\BlankLineBetweenStatementGroupsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/BlankLineBetweenStatementGroupsFixer.php")
    }

    fn priority(&self) -> i32 {
        -2
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        (0..s.len()).any(|i| is_variable(s, i) || s.is_punct(Some(i), b"::"))
            && !(0..s.len()).any(|i| is_inline_html(s, i))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let first_appearances = first_appearances(s);
            let mut changed = fix_body(s, 0, s.len(), &first_appearances);
            for i in (0..s.len()).rev() {
                if is_brace(s, i)
                    && let Some(end) = s.match_forward(i)
                {
                    changed |= fix_body(s, i, end, &first_appearances);
                }
            }
            changed
        })
    }
}

/// Inline HTML, but not the line break that PHP lexes as part of the "?>".
fn is_inline_html(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::InlineHtml
        && !(i > 0
            && s.kind(i - 1) == Kind::CloseTag
            && matches!(s.at(i).value.as_slice(), b"\n" | b"\r\n" | b"\r"))
}

/// A variable with a name, not the "$" of "$$a".
fn is_variable(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Variable && s.at(i).value != b"$"
}

/// The "{" at i is a plain one: not that of a dynamic name, a group import or
/// property hooks.
fn is_brace(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{")
        && !s.prev_meaningful(i).is_some_and(|p| {
            s.at(p).is(Kind::Variable, b"$")
                || s.is_any_punct(Some(p), &[b"->", b"?->", b"::", b"\\"])
        })
        && !opens_hooks(s, i)
}

/// The "{" at i opens property hooks, also abstract ones and not the arms of a
/// "match" on a constant named get or set.
fn opens_hooks(s: &Stream, i: usize) -> bool {
    let of_match = s
        .prev_meaningful(i)
        .and_then(|close| s.match_backward(close))
        .is_some_and(|open| s.is_keyword(s.prev_meaningful(open), b"match"));
    !of_match && (s.opens_property_hooks(i, true) || opens_abstract_hook(s, i))
}

/// The "{" at i opens hooks that start like "{ set(int $value);".
fn opens_abstract_hook(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    while let Some(end) = next.and_then(|n| s.attribute_end(n)) {
        next = s.next_meaningful(end);
    }
    while s.is_keyword(next, b"final") || s.is_punct(next, b"&") {
        next = next.and_then(|n| s.next_meaningful(n));
    }
    let Some(name) = next.filter(|&n| {
        let v = &s.at(n).value;
        s.kind(n) == Kind::Ident
            && (v.eq_ignore_ascii_case(b"get") || v.eq_ignore_ascii_case(b"set"))
    }) else {
        return false;
    };
    let after = s
        .next_meaningful(name)
        .filter(|&open| s.is_punct(Some(open), b"("))
        .and_then(|open| s.match_forward(open))
        .and_then(|close| s.next_meaningful(close));
    s.is_punct(after, b";") && is_after_property(s, i)
}

/// A property stands before the "{" at i, with or without a default value.
fn is_after_property(s: &Stream, i: usize) -> bool {
    let mut prev = s.prev_meaningful(i);
    if prev.is_some_and(|p| is_variable(s, p)) {
        return true;
    }
    while let Some(p) = prev {
        if s.is_punct(Some(p), b"=") {
            return s.prev_meaningful(p).is_some_and(|p| is_variable(s, p));
        }
        if s.is_any_punct(Some(p), &[b";", b"{", b"}"])
            || s.is_keyword(Some(p), b"function")
            || matches!(s.kind(p), Kind::OpenTag | Kind::CloseTag)
        {
            return false;
        }
        let start = if s.is_punct(Some(p), b")") {
            s.match_backward(p)
        } else {
            Some(p)
        };
        prev = start.and_then(|start| s.prev_meaningful(start));
    }
    false
}

struct Scope {
    end: usize,
    is_class: bool,
    variables: HashSet<Vec<u8>>,
}

/// The variables that do not appear earlier in the same function, property hook
/// or file scope. Properties are left out.
fn first_appearances(s: &Stream) -> HashSet<usize> {
    let mut functions = property_hook_ranges(s);
    functions.extend(function_ranges(s));
    let classes = class_ranges(s);

    let scope_to = |end, is_class| Scope {
        end,
        is_class,
        variables: HashSet::new(),
    };
    let mut found = HashSet::new();
    let mut scope = scope_to(s.len(), false);
    let mut outer = Vec::new();
    for i in 0..s.len() {
        while scope.end < i
            && let Some(last) = outer.pop()
        {
            scope = last;
        }
        let class_end = classes.get(&i);
        if let Some(&end) = functions.get(&i).or(class_end) {
            let inner = scope_to(end, class_end.is_some());
            outer.push(std::mem::replace(&mut scope, inner));
        }
        if !scope.is_class && is_variable(s, i) && scope.variables.insert(s.at(i).value.to_vec()) {
            found.insert(i);
        }
    }
    found
}

/// The end of the body of each function, method and closure, by its keyword.
fn function_ranges(s: &Stream) -> HashMap<usize, usize> {
    let range = |i: usize| {
        let mut open = s.next_meaningful(i)?;
        if s.is_punct(Some(open), b"&") {
            open = s.next_meaningful(open)?;
        }
        if !s.is_punct(Some(open), b"(") {
            open = s.next_meaningful(open)?;
        }
        // "use function foo;" has no parentheses
        if !s.is_punct(Some(open), b"(") {
            return None;
        }
        let close = s.match_forward(open)?;
        let body = (close + 1..s.len()).find(|&j| is_brace(s, j) || s.is_punct(Some(j), b";"))?;
        Some((i, s.match_forward(body)?))
    };
    (0..s.len())
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(range)
        .collect()
}

/// The end of each property hook that has a body, by its first token.
fn property_hook_ranges(s: &Stream) -> HashMap<usize, usize> {
    let mut ranges = HashMap::new();
    for brace in (0..s.len()).filter(|&i| s.is_punct(Some(i), b"{") && opens_hooks(s, i)) {
        let Some(end) = s.match_forward(brace) else {
            continue;
        };
        let mut start = brace + 1;
        let mut i = start;
        while i < end {
            if s.is_punct(Some(i), b";") {
                start = i + 1;
            } else if is_brace(s, i)
                && let Some(close) = s.match_forward(i)
            {
                ranges.insert(start, close);
                i = close;
                start = i + 1;
            }
            i += 1;
        }
    }
    ranges
}

/// The end of each class, interface, trait and enum, by its keyword.
fn class_ranges(s: &Stream) -> HashMap<usize, usize> {
    (0..s.len())
        .filter(|&i| s.is_class_like(i) && !s.is_punct(s.prev_meaningful(i), b"::"))
        .filter_map(|i| {
            let open = (i + 1..s.len()).find(|&j| is_brace(s, j))?;
            Some((i, s.match_forward(open)?))
        })
        .collect()
}

/// What statements have to share to stand together.
#[derive(PartialEq)]
enum Group {
    Initialization,
    Assignment,
    /// With the target of the call.
    Invocation(Vec<u8>),
}

fn fix_body(s: &mut Stream, start: usize, end: usize, first_appearances: &HashSet<usize>) -> bool {
    let mut changed = false;
    let mut previous: Option<(Group, usize)> = None;
    let mut next = s.next_meaningful(start);
    while let Some(i) = next.filter(|&i| i < end) {
        let statement_end = statement_end(s, i, end);
        let group = if s.is_punct(Some(statement_end), b";") {
            classify(s, i, statement_end, first_appearances)
        } else {
            None
        };
        if let (Some(group), Some((previous_group, previous_end))) = (&group, &previous)
            && group != previous_group
        {
            changed |= ensure_blank_line(s, *previous_end, i);
        }
        previous = group.map(|group| (group, statement_end));
        next = s.next_meaningful(statement_end);
    }
    changed
}

fn starts_expression(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"++", b"--"])
        || s.is_any_keyword(Some(i), &[b"list", b"unset"])
        || is_name_part(s, i)
        || is_variable(s, i)
        || opens_destructuring(s, i)
}

/// The "[" that starts a statement at i is that of "[$a, $b] = ...".
fn opens_destructuring(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"[")
        && s.match_forward(i)
            .is_some_and(|close| s.is_punct(s.next_meaningful(close), b"="))
}

/// T_STRING, T_NS_SEPARATOR or T_STATIC.
fn is_name_part(s: &Stream, i: usize) -> bool {
    /// Words that PHP has own tokens for, but the lexer takes for names.
    const RESERVED: &[&[u8]] = &[
        b"exit",
        b"die",
        b"eval",
        b"namespace",
        b"__halt_compiler",
        b"__class__",
        b"__dir__",
        b"__file__",
        b"__function__",
        b"__line__",
        b"__method__",
        b"__namespace__",
        b"__property__",
        b"__trait__",
    ];
    if s.is_punct(Some(i), b"\\") || s.is_keyword(Some(i), b"static") {
        return true;
    }
    s.kind(i) == Kind::Ident
        && (s.is_punct(s.prev_meaningful(i), b"\\")
            || !RESERVED
                .iter()
                .any(|word| s.at(i).value.eq_ignore_ascii_case(word)))
}

/// The last token of the statement at start: a ";", a closing tag, the colon of
/// a case label or of the alternative syntax, or the "}" of a block.
fn statement_end(s: &Stream, start: usize, body_end: usize) -> usize {
    const COLON_HEADERS: &[&[u8]] = &[
        b"case", b"declare", b"default", b"else", b"elseif", b"for", b"foreach", b"if", b"switch",
        b"while",
    ];
    let is_expression = starts_expression(s, start);
    let ends_with_colon = s.is_any_keyword(Some(start), COLON_HEADERS);
    let mut open_ternaries = 0;
    let mut i = start;
    loop {
        if s.is_punct(Some(i), b";") || s.kind(i) == Kind::CloseTag {
            return i;
        }
        if ends_with_colon && is_ternary_mark(s, i) {
            open_ternaries += 1;
        }
        if ends_with_colon && s.is_punct(Some(i), b":") && !s.is_return_type_colon(i) {
            if open_ternaries == 0 {
                return i;
            }
            open_ternaries -= 1;
        }
        let is_block = is_brace(s, i);
        i = block_end(s, i).unwrap_or(i);
        if is_block && !is_expression {
            return i;
        }
        match s.next_meaningful(i).filter(|&next| next < body_end) {
            Some(next) => i = next,
            None => return i,
        }
    }
}

/// The group of the statement, None when it is of no kind that is grouped.
fn classify(
    s: &Stream,
    start: usize,
    end: usize,
    first_appearances: &HashSet<usize>,
) -> Option<Group> {
    if s.is_any_punct(Some(start), &[b"++", b"--"]) || s.is_keyword(Some(start), b"unset") {
        return Some(Group::Assignment);
    }
    if s.is_keyword(Some(start), b"list") || opens_destructuring(s, start) {
        return Some(Group::Initialization);
    }

    let mut has_call = false;
    let mut has_access = false;
    let mut first_property = None;
    let mut receiver = Vec::new();
    let mut i = start;
    if is_variable(s, start) {
        receiver.extend_from_slice(&s.at(start).value);
        i = s.next_meaningful(start)?;
    } else if is_name_part(s, start) {
        while is_name_part(s, i) {
            receiver.extend_from_slice(&s.at(i).value);
            i = s.next_meaningful(i)?;
        }
        if s.is_punct(Some(i), b"(") {
            // function calls share one empty target
            has_call = true;
            receiver.clear();
            i = s.next_meaningful(s.match_forward(i)?)?;
        } else if !s.is_punct(Some(i), b"::") {
            return None;
        }
    } else {
        return None;
    }

    loop {
        if s.is_any_punct(Some(i), &[b"->", b"?->", b"::"]) {
            let name = s.next_meaningful(i)?;
            let is_class_constant =
                s.is_punct(Some(i), b"::") && s.at(name).value.eq_ignore_ascii_case(b"class");
            let is_word = s.kind(name) == Kind::Ident && !is_class_constant;
            if !is_word && !is_variable(s, name) {
                return None;
            }
            let next = s.next_meaningful(name)?;
            if s.is_punct(Some(next), b"(") {
                has_call = true;
                i = s.next_meaningful(s.match_forward(next)?)?;
                continue;
            }
            if !has_access && !has_call && is_word {
                first_property = Some(name);
            }
            has_access = true;
            i = next;
        } else if s.is_punct(Some(i), b"[") {
            has_access = true;
            i = s.next_meaningful(s.match_forward(i)?)?;
        } else {
            break;
        }
    }

    if s.is_punct(Some(i), b"=") {
        let is_first = !has_call && !has_access && first_appearances.contains(&start);
        return Some(if is_first {
            Group::Initialization
        } else {
            Group::Assignment
        });
    }
    if is_assignment(s.at(i)) || s.is_any_punct(Some(i), &[b"++", b"--"]) {
        return Some(Group::Assignment);
    }
    if i != end || !has_call {
        return None;
    }
    let property = first_property.map(|p| s.at(p).value.as_slice());
    Some(Group::Invocation(target(&receiver, property)))
}

/// What a call is made on: the variable or class that the chain starts with.
/// "$this", self, static and parent are the same, "$this->foo" is its own.
fn target(receiver: &[u8], first_property: Option<&[u8]>) -> Vec<u8> {
    let lower = receiver.to_ascii_lowercase();
    if receiver == b"$this" {
        return match first_property {
            Some(name) => [b"$this->", name].concat(),
            None => receiver.to_vec(),
        };
    }
    if matches!(lower.as_slice(), b"self" | b"static" | b"parent") {
        return b"$this".to_vec();
    }
    if receiver.starts_with(b"$") {
        return receiver.to_vec();
    }
    lower.strip_prefix(b"\\").unwrap_or(&lower).to_vec()
}

fn ensure_blank_line(s: &mut Stream, previous_end: usize, start: usize) -> bool {
    let mut first_break = None;
    for i in (previous_end + 1..start).filter(|&i| s.kind(i) == Kind::Whitespace) {
        match line_breaks(&s.at(i).value) {
            0 => {}
            1 => first_break = first_break.or(Some(i)),
            _ => return false,
        }
    }
    let Some(i) = first_break else {
        return false;
    };
    let v = &s.at(i).value;
    let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
    let v = [b"\n", &v[blanks..]].concat();
    s.set_value(i, v);
    true
}
