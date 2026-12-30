use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Sorts the members of union and intersection types, null first.
pub struct OrderedTypes;

impl Fixer for OrderedTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/OrderedTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "sort_algorithm": "alpha" or "none"; "null_adjustment": "always_first",
    /// "always_last" or "none"; "case_sensitive": a bool.
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let mut o = DEFAULT;
        if let Some(algorithm) = config.get("sort_algorithm").and_then(Value::as_str) {
            o.sorts = algorithm != "none";
        }
        match config.get("null_adjustment").and_then(Value::as_str) {
            Some("always_first") => o.null = Null::First,
            Some("always_last") => o.null = Null::Last,
            Some("none") => o.null = Null::Keep,
            _ => {}
        }
        if let Some(case_sensitive) = config.get("case_sensitive").and_then(Value::as_bool) {
            o.case_sensitive = case_sensitive;
        }
        with_options(OrderedTypes, o, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&DEFAULT, s)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Null {
    First,
    Last,
    Keep,
}

#[derive(Clone, Copy)]
struct Options {
    sorts: bool,
    null: Null,
    case_sensitive: bool,
}

const DEFAULT: Options = Options {
    sorts: true,
    null: Null::First,
    case_sensitive: false,
};

fn fix_with(o: &Options, s: &mut Stream) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        if s.is_any_punct(Some(i), &[b"|", b"&"])
            && let Some((start, end)) = type_around(s, i)
        {
            changed |= sort_members(o, s, start, end, i);
            // PHP-CS-Fixer sorts a type once, at its first glue
            i = end;
        }
        i += 1;
    }
    changed
}

/// First and last token of the declared type that the glue at i is in.
fn type_around(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let previous = s.prev_non_whitespace(i)?;
    let next = s.next_non_whitespace(i)?;
    let is_glue = s.is_type_name(previous)
        && (s.is_type_name(next) || s.is_any_punct(Some(next), &[b"?", b"\\"]));
    if !is_glue {
        return None;
    }
    let before = s.before_type(i)?;
    let mut last = i;
    let mut after = next;
    while s.is_type_part(after) {
        last = after;
        after = s.next_non_whitespace(after)?;
    }
    if s.is_punct(Some(after), b"...") {
        after = s.next_non_whitespace(after)?;
    }
    // the "&" of a by-reference parameter
    if s.is_punct(Some(last), b"&") {
        last = s.prev_non_whitespace(last)?;
    }
    if last < i {
        return None;
    }
    let mut first = s.next_non_whitespace(before)?;
    let mut has_modifier = s.is_property_modifier(before);
    // "static" is a modifier in "private static null|int $a", but a type in "static|null"
    if s.is_keyword(Some(first), b"static")
        && let Some(after) = s
            .next_non_whitespace(first)
            .filter(|&n| s.is_type_name(n) || s.is_punct(Some(n), b"\\"))
    {
        first = after;
        has_modifier = true;
    }
    let is_declared = if s.is_punct(Some(before), b":") {
        s.is_return_type_colon(before)
    } else if s.is_punct(Some(before), b"(") && s.is_keyword(s.prev_meaningful(before), b"catch") {
        true
    } else {
        s.kind(after) == Kind::Variable
            && (has_modifier
                || (s.is_any_punct(Some(before), &[b"(", b","])
                    && s.enclosing_parameter_list(i).is_some()))
    };
    is_declared.then_some((first, last))
}

/// Leaves a type with both glues, "?", comments or line breaks alone.
fn sort_members(o: &Options, s: &mut Stream, start: usize, end: usize, glue: usize) -> bool {
    let glue = s.at(glue).clone();
    let mut members: Vec<(Vec<u8>, Vec<Token>)> = vec![Default::default()];
    for t in &s.tokens()[start..=end] {
        if t.is(Kind::Punct, &glue.value) {
            members.push(Default::default());
        } else if t.is_comment() || t.has_newline() || (t.kind == Kind::Punct && t.value != b"\\") {
            return false;
        } else if t.kind != Kind::Whitespace
            && let Some((name, tokens)) = members.last_mut()
        {
            name.extend(&t.value);
            tokens.push(t.clone());
        }
    }
    let key = |name: &[u8]| {
        let name = name.strip_prefix(b"\\").unwrap_or(name);
        if o.case_sensitive {
            name.to_vec()
        } else {
            name.to_ascii_lowercase()
        }
    };
    let mut sorted = members.clone();
    if o.sorts {
        sorted.sort_by_key(|(name, _)| key(name));
    }
    if o.null != Null::Keep {
        let is_null = |name: &[u8]| {
            name.strip_prefix(b"\\")
                .unwrap_or(name)
                .eq_ignore_ascii_case(b"null")
        };
        let (nulls, rest): (Vec<_>, Vec<_>) =
            sorted.into_iter().partition(|(name, _)| is_null(name));
        sorted = if o.null == Null::First {
            [nulls, rest].concat()
        } else {
            [rest, nulls].concat()
        };
    }
    if sorted == members {
        return false;
    }
    let tokens: Vec<Vec<Token>> = sorted.into_iter().map(|(_, tokens)| tokens).collect();
    s.replace_range(start, end, tokens.join(&glue));
    true
}
