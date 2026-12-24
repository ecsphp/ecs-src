use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::spaces_to_tabs;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Sorts the traits of a class by name.
pub struct TraitUseOrder;

impl Fixer for TraitUseOrder {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/TraitUseOrderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let case_sensitive = options.get("caseSensitive").and_then(Value::as_bool);
        with_options(
            TraitUseOrder,
            case_sensitive.unwrap_or(false),
            |&case_sensitive, s| fix_with(case_sensitive, s),
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

fn fix_with(case_sensitive: bool, s: &mut Stream) -> bool {
    let mut changed = false;
    for &(start, end) in trait_uses(s).iter().flatten().rev() {
        changed |= sort_names(s, start, end, case_sensitive);
    }
    if changed {
        // the sorted names are the ones to sort the uses by
        relex(s);
    }
    let mut moved = false;
    for uses in trait_uses(s).iter().rev() {
        moved |= sort_uses(s, uses, case_sensitive);
    }
    if moved {
        relex(s);
    }
    changed || moved
}

/// The trait uses of each class: the "use", and the ";" or "}" that ends it.
pub(super) fn trait_uses(s: &Stream) -> Vec<Vec<(usize, usize)>> {
    let mut classes = Vec::new();
    // for each open brace the uses of the class it belongs to
    let mut scopes: Vec<Option<Vec<(usize, usize)>>> = Vec::new();
    let mut end = 0;
    for i in 0..s.len() {
        if i < end {
            continue;
        }
        if s.is_punct(Some(i), b"{") {
            let is_class = s.brace_owner(i).is_some_and(|owner| s.is_class_like(owner));
            scopes.push(is_class.then(Vec::new));
        } else if s.is_punct(Some(i), b"}") {
            classes.extend(scopes.pop().flatten().filter(|uses| !uses.is_empty()));
        } else if s.is_keyword(Some(i), b"use")
            && let Some(Some(uses)) = scopes.last_mut()
            && let Some(close) = use_end(s, i)
        {
            uses.push((i, close));
            end = close + 1;
        }
    }
    classes
}

fn use_end(s: &Stream, start: usize) -> Option<usize> {
    let end = s.next_punct(start, &[b";", b"{"])?;
    if s.is_punct(Some(end), b"{") {
        return s.match_forward(end);
    }
    Some(end)
}

/// First and last token of each name in a "use A, B;".
fn names(s: &Stream, start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut names: Vec<(usize, usize)> = Vec::new();
    for i in start + 1..=end {
        if s.is_any_punct(Some(i), &[b";", b"{"]) {
            break;
        }
        if s.kind(i) != Kind::Ident && !s.is_punct(Some(i), b"\\") {
            continue;
        }
        let is_slash = |j: usize| s.is_punct(Some(j), b"\\");
        let continues = |name: &&mut (usize, usize)| {
            s.next_meaningful(name.1) == Some(i) && (is_slash(i) || is_slash(name.1))
        };
        match names.last_mut().filter(continues) {
            Some(name) => name.1 = i,
            None => names.push((i, i)),
        }
    }
    names
}

/// The parts of the name, in lower case unless the case counts.
fn sort_key(tokens: &[Token], case_sensitive: bool) -> Vec<Vec<u8>> {
    let parts = tokens.iter().filter(|t| t.kind == Kind::Ident);
    if case_sensitive {
        return parts.map(|t| t.value.to_vec()).collect();
    }
    parts.map(|t| t.value.to_ascii_lowercase()).collect()
}

fn text(tokens: &[Token]) -> Vec<u8> {
    tokens.iter().flat_map(|t| t.value.to_vec()).collect()
}

/// Puts the texts in the places of the ranges, without moving any index.
fn fill(s: &mut Stream, ranges: &[(usize, usize)], texts: Vec<Vec<u8>>) {
    for (&(from, to), text) in ranges.iter().zip(texts) {
        (from + 1..=to).for_each(|i| s.clear(i));
        s.set_value(from, text);
    }
}

fn sort_names(s: &mut Stream, start: usize, end: usize, case_sensitive: bool) -> bool {
    let names = names(s, start, end);
    let mut sorted = names.clone();
    sorted.sort_by_cached_key(|&(from, to)| sort_key(&s.tokens()[from..=to], case_sensitive));
    if sorted == names {
        return false;
    }
    let texts = sorted
        .iter()
        .map(|&(from, to)| text(&s.tokens()[from..=to]))
        .collect();
    fill(s, &names, texts);
    true
}

/// The comments before a statement move with it.
fn sort_uses(s: &mut Stream, uses: &[(usize, usize)], case_sensitive: bool) -> bool {
    let mut statements = Vec::new();
    for &(start, end) in uses {
        let Some(&(from, to)) = names(s, start, end).first() else {
            return false;
        };
        let name = Stream::from_source(&[b"<?php ", &text(&s.tokens()[from..=to])[..]].concat());
        let key = sort_key(name.tokens(), case_sensitive);
        statements.push((key, (with_comments(s, start), end)));
    }
    let ranges: Vec<(usize, usize)> = statements.iter().map(|statement| statement.1).collect();
    statements.sort_by(|a, b| a.0.cmp(&b.0));
    if statements
        .iter()
        .map(|statement| statement.1)
        .eq(ranges.iter().copied())
    {
        return false;
    }
    let texts = statements
        .iter()
        .map(|&(_, (from, to))| spaces_to_tabs(&text(&s.tokens()[from..=to])))
        .collect();
    fill(s, &ranges, texts);
    true
}

fn with_comments(s: &Stream, start: usize) -> usize {
    let mut first = start;
    while let Some(prev) = s.prev_non_whitespace(first) {
        match s.kind(prev) {
            Kind::DocComment if first == start => return prev,
            Kind::Comment => first = prev,
            _ => break,
        }
    }
    first
}
