use std::cell::Cell;

use super::slevomat_type_hints_shared::{is_type_hint, type_start};
use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::class_statements::{StatementKind, class_statements, is_member_modifier};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{Names, function_paren};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Sorts the modifiers of a property and spaces its type: "static public ? int  $a" to "public static ?int $a".
pub struct SlevomatPropertyDeclaration;

impl Fixer for SlevomatPropertyDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/PropertyDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let order = sniff_properties::strings(options, "modifiersOrder");
        let options = Options {
            groups: modifier_groups(&order.unwrap_or_default()),
            check_promoted: sniff_properties::bool(options, "checkPromoted", false),
            multiple_spaces: sniff_properties::bool(
                options,
                "enableMultipleSpacesBetweenModifiersCheck",
                false,
            ),
        };
        with_options(SlevomatPropertyDeclaration, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut properties: Vec<(usize, usize)> = class_statements(s)
            .into_iter()
            .flatten()
            .filter(|m| m.kind == StatementKind::Property)
            .map(|m| (m.start, m.key))
            .collect();
        properties.sort_by_key(|&(start, _)| std::cmp::Reverse(start));
        let mut changed = false;
        for (start, variable) in properties {
            changed |= fix_property(s, start, variable);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_property(s: &mut Stream, start: usize, variable: usize) -> bool {
    let mut modifiers = vec![start];
    while let Some(next) = modifiers
        .last()
        .and_then(|&last| s.next_meaningful(last))
        .filter(|&next| is_member_modifier(s, next))
    {
        modifiers.push(next);
    }
    let last = modifiers[modifiers.len() - 1];
    let mut changed = false;

    let type_start = s.next_meaningful(last).filter(|&i| i != variable);
    if let Some(type_start) = type_start {
        let type_end = s.prev_meaningful(variable).unwrap_or(type_start);
        changed |= set_space_after(s, type_end, b" ");
        if s.is_punct(Some(type_start), b"?")
            && s.kind(type_start + 1) == Kind::Whitespace
            && !s.at(type_start + 2).is_comment()
        {
            s.remove_at(type_start + 1);
            changed = true;
        }
        changed |= set_space_after(s, last, b" ");
    }

    let mut sorted = modifiers.clone();
    sorted.sort_by_key(|&i| position(&s.at(i).value));
    if sorted != modifiers {
        let values: Vec<&[u8]> = sorted.iter().map(|&i| s.at(i).value.as_slice()).collect();
        let sorted = Token::new(Kind::Unknown, values.join(&b" "[..]));
        s.replace_range(start, last, vec![sorted]);
        changed = true;
    }
    changed
}

fn position(modifier: &[u8]) -> Option<usize> {
    const ORDER: &[&[u8]] = &[
        b"final",
        b"abstract",
        b"var",
        b"public",
        b"public(set)",
        b"protected",
        b"protected(set)",
        b"private",
        b"private(set)",
        b"static",
        b"readonly",
    ];
    ORDER.iter().position(|m| modifier.eq_ignore_ascii_case(m))
}

/// TokenHelper::PROPERTY_MODIFIERS_TOKEN_CODES.
const MODIFIERS: &[&str] = &[
    "final",
    "abstract",
    "var",
    "public",
    "public(set)",
    "protected",
    "protected(set)",
    "private",
    "private(set)",
    "readonly",
    "static",
];

const DEFAULT_ORDER: &[&str] = &[
    "final, abstract",
    "var, public, public(set), protected, protected(set), private, private(set)",
    "static, readonly",
];

struct Options {
    /// None for an unknown modifier, where Slevomat throws.
    groups: Option<Vec<Vec<String>>>,
    check_promoted: bool,
    multiple_spaces: bool,
}

/// The modifiers of each group of the order, in lower case.
fn modifier_groups(order: &[String]) -> Option<Vec<Vec<String>>> {
    let default: Vec<String> = DEFAULT_ORDER.iter().map(|g| g.to_string()).collect();
    let order = if order.is_empty() { &default } else { order };
    let group = |group: &String| -> Option<Vec<String>> {
        let group = group.to_lowercase();
        let modifiers = group.split(',').map(|m| m.trim().to_string());
        modifiers
            .map(|m| MODIFIERS.contains(&m.as_str()).then_some(m))
            .collect()
    };
    order.iter().map(group).collect()
}

/// The sniff as Slevomat runs it; a file with modifiers to sort in an order
/// that names an unknown one stays as it is.
fn fix_with(options: &Options, s: &mut Stream) -> bool {
    let original = s.render();
    let aborted = Cell::new(false);
    let changed = fix_file(s, |f| {
        let n = Names::new(f);
        for i in 0..f.len() {
            if !aborted.get() && is_modifier(f, i) && !process(f, &n, i, options) {
                aborted.set(true);
            }
        }
    });
    if aborted.get() {
        if changed {
            s.replace_range(0, s.len() - 1, lex(&original));
        }
        return false;
    }
    changed
}

fn is_modifier(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Keyword
        && MODIFIERS
            .iter()
            .any(|m| f.orig(i).eq_ignore_ascii_case(m.as_bytes()))
}

fn is_open_parenthesis(f: &PhpcsFile, n: &Names, i: usize) -> bool {
    f.is(i, b"(") && !n.is_type_operator(i)
}

/// False when the order of the modifiers cannot be told.
fn process(f: &PhpcsFixer, n: &Names, modifier: usize, options: &Options) -> bool {
    if f.is_keyword(f.prev_effective(modifier), b"as") {
        return true;
    }
    let Some(next) = f
        .next_effective(modifier + 1)
        .filter(|&j| !is_modifier(f, j))
    else {
        return true;
    };
    if f.is_keyword(modifier, b"static")
        && (f.is_any(next, &[b"::", b"{", b";"])
            || is_open_parenthesis(f, n, next)
            || f.is(next, b"|") && n.is_type_operator(next))
    {
        return true;
    }
    let is_class = |j: usize| f.is_keyword(j, b"class") && !f.is(f.prev_effective(j), b"::");
    let stops = |j: usize| is_class(j) || n.is_function(j) || f.is_keyword(j, b"const");
    let Some(v) = f.next(modifier + 1, |j| stops(j) || f.is_variable(j)) else {
        return true;
    };
    if !f.is_variable(v) || !is_property(f, n, v, options.check_promoted) {
        return true;
    }
    let first = start_pointer(f, n, v);
    if !check_modifiers_order(f, first, modifier, options) {
        return false;
    }
    if options.multiple_spaces {
        check_spaces_between_modifiers(f, first, modifier);
    }
    check_type_hint_spacing(f, n, v, modifier);
    true
}

/// PropertyHelper::isProperty.
fn is_property(f: &PhpcsFile, n: &Names, v: usize, promoted: bool) -> bool {
    let is_type = |j: usize| f.is_empty(j) || is_type_hint(f, n, j) || n.is_nullable_mark(j);
    let Some(mut p) = f.prev(v, |j| !is_type(j)) else {
        return false;
    };
    if f.is_any_keyword(p, &[b"final", b"abstract"]) {
        return true;
    }
    let mut before = Some(p);
    if f.is_keyword(p, b"static") {
        before = f.prev_effective(p);
    }
    if let Some(scope) = before.filter(|&j| is_scope_modifier(f, j)) {
        p = scope;
        if !f.around(p).any(|open| is_open_parenthesis(f, n, open)) {
            return true;
        }
        let Some(constructor) = f.prev(p, |j| n.is_function(j)) else {
            return true;
        };
        let close = function_paren(f, constructor).and_then(|open| f.closer(open));
        return close.is_some_and(|close| close < p) || promoted;
    }
    let mut conditions = f
        .around(v)
        .filter(|&open| f.is(open, b"{"))
        .filter_map(|open| f.scope_condition(open));
    if !conditions
        .next()
        .is_some_and(|owner| f.is_class_like(owner))
    {
        return false;
    }
    let ends = |j: usize| f.is_any(j, &[b";", b"}", b"{"]);
    let is_function = |j: usize| f.is_any_keyword(j, &[b"function", b"fn"]);
    if f.prev(v, |j| is_function(j) || ends(j))
        .is_some_and(is_function)
    {
        return false;
    }
    if let Some(open) = f.prev(v, |j| is_open_parenthesis(f, n, j))
        && f.closer(open).is_some_and(|close| close > v)
        && let Some(hook) = f.prev_effective(open)
        && matches!(f.content(hook), b"get" | b"set")
    {
        return false;
    }
    if let Some(open) = f.prev(v, |j| f.is(j, b"{"))
        && f.closer(open).is_some_and(|close| close > v)
        && f.scope_condition(open).is_none()
    {
        return false;
    }
    true
}

/// Tokens::SCOPE_MODIFIERS and "readonly".
fn is_scope_modifier(f: &PhpcsFile, i: usize) -> bool {
    is_modifier(f, i) && !f.is_any_keyword(i, &[b"final", b"abstract", b"var", b"static"])
}

/// PropertyHelper::getStartPointer.
fn start_pointer(f: &PhpcsFile, n: &Names, v: usize) -> usize {
    let ends = |j: usize| f.is_any(j, &[b";", b"}", b"{", b","]) || is_open_parenthesis(f, n, j);
    let floor = f.prev(v, ends).unwrap_or(0);
    let mut start = (floor..v).rev().find(|&j| !f.is_empty(j)).unwrap_or(0);
    while let Some(modifier) = (floor..start).rev().find(|&j| is_modifier(f, j)) {
        start = modifier;
    }
    start
}

fn modifier_pointers(f: &PhpcsFile, first: usize, last: usize) -> Vec<usize> {
    (first..=last).filter(|&j| is_modifier(f, j)).collect()
}

fn joined(f: &PhpcsFile, modifiers: &[usize]) -> Vec<u8> {
    let contents: Vec<&[u8]> = modifiers.iter().map(|&m| f.content(m)).collect();
    contents.join(&b" "[..])
}

fn check_modifiers_order(f: &PhpcsFixer, first: usize, last: usize, options: &Options) -> bool {
    let modifiers = modifier_pointers(f, first, last);
    if modifiers.len() < 2 {
        return true;
    }
    let Some(groups) = &options.groups else {
        return false;
    };
    let all: Vec<&String> = groups.iter().flatten().collect();
    let expected = |m: usize| {
        let name = f.orig(m).to_ascii_lowercase();
        let position = all.iter().position(|known| known.as_bytes() == name);
        position.unwrap_or(all.len())
    };
    let mut sorted = modifiers.clone();
    sorted.sort_by_key(|&m| expected(m));
    if sorted != modifiers {
        f.changeset(|| f.change(first, last, &joined(f, &sorted)));
    }
    true
}

fn check_spaces_between_modifiers(f: &PhpcsFixer, first: usize, last: usize) {
    let modifiers = modifier_pointers(f, first, last);
    let is_spaced = |pair: &[usize]| f.content_of(pair[0] + 1..pair[1]) == b" ";
    if modifiers.len() >= 2 && !modifiers.windows(2).all(is_spaced) {
        f.changeset(|| f.change(first, last, &joined(f, &modifiers)));
    }
}

fn check_type_hint_spacing(f: &PhpcsFixer, n: &Names, v: usize, last: usize) {
    let Some(end) = (last..v).rev().find(|&j| is_type_hint(f, n, j)) else {
        return;
    };
    let start = type_start(f, n, end);
    let before = (last..start).rev().find(|&j| !f.is_empty(j));
    let nullability = before.filter(|&j| n.is_nullable_mark(j));
    for i in [last, end] {
        if f.kind(i + 1) != Kind::Whitespace {
            f.changeset(|| f.add(i, b" "));
        } else if f.content(i + 1) != b" " {
            f.changeset(|| f.replace_tabs(i + 1, b" "));
        }
    }
    if let Some(mark) = nullability.filter(|&mark| mark + 1 != start) {
        f.changeset(|| f.clear(mark + 1));
    }
}
