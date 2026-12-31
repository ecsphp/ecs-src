use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts traits by name.
#[derive(Clone, Copy, Default)]
pub struct OrderedTraits {
    pub case_sensitive: bool,
}

impl Fixer for OrderedTraits {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\OrderedTraitsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/OrderedTraitsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("case_sensitive").and_then(Value::as_bool) {
            f.case_sensitive = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for group in trait_groups(s).iter().rev() {
            changed |= sort_group(s, group, self.case_sensitive);
        }
        changed
    }
}

/// First and last token of the "use" statements that follow one another. The
/// comments before a statement belong to it.
fn trait_groups(s: &Stream) -> Vec<Vec<(usize, usize)>> {
    let mut groups = Vec::new();
    let mut group = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s.at(i).is_trivia() {
            i += 1;
            continue;
        }
        let Some(end) = trait_use_end(s, i) else {
            if !group.is_empty() {
                groups.push(std::mem::take(&mut group));
            }
            i += 1;
            continue;
        };
        let after = s.prev_meaningful(i).map_or(0, |p| p + 1);
        let start = (after..i).find(|&j| s.kind(j) != Kind::Whitespace);
        group.push((start.unwrap_or(i), end));
        i = end + 1;
    }
    groups
}

fn trait_use_end(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_keyword(Some(i), b"use") {
        return None;
    }
    let name = s.next_meaningful(i)?;
    let is_name = s.kind(name) == Kind::Ident || s.is_punct(Some(name), b"\\");
    if !is_name || !s.in_class_like_body(i) {
        return None;
    }
    let end = s.next_punct(i, &[b";", b"{"])?;
    if s.is_punct(Some(end), b"{") {
        return s.match_forward(end);
    }
    Some(end)
}

fn sort_group(s: &mut Stream, group: &[(usize, usize)], case_sensitive: bool) -> bool {
    let (Some(&(first, _)), Some(&(_, last))) = (group.first(), group.last()) else {
        return false;
    };
    let mut statements: Vec<Vec<Token>> = group
        .iter()
        .map(|&(start, end)| sort_names(&s.tokens()[start..=end], case_sensitive))
        .collect();
    statements.sort_by_cached_key(|statement| {
        let end = statement.iter().position(ends_names);
        sort_key(&statement[..end.unwrap_or(statement.len())], case_sensitive)
    });
    let mut sorted = Vec::new();
    for (k, statement) in statements.into_iter().enumerate() {
        sorted.extend(statement);
        if let Some(&(next, _)) = group.get(k + 1) {
            sorted.extend_from_slice(&s.tokens()[group[k].1 + 1..next]);
        }
    }
    sorted != s.tokens()[first..=last] && s.replace_reordered(first, last, sorted)
}

fn is_name(t: &Token) -> bool {
    t.kind == Kind::Ident || t.is(Kind::Punct, b"\\")
}

fn ends_names(t: &Token) -> bool {
    t.is(Kind::Punct, b";") || t.is(Kind::Punct, b"{")
}

/// The names, in lower case unless the case counts, without the "\" at the start.
fn sort_key(tokens: &[Token], case_sensitive: bool) -> Vec<u8> {
    let names = tokens.iter().filter(|t| is_name(t));
    names
        .flat_map(|t| t.value.iter().copied())
        .map(|c| {
            if case_sensitive {
                c
            } else {
                c.to_ascii_lowercase()
            }
        })
        .skip_while(|&c| c == b'\\')
        .collect()
}

/// Sorts the names in one "use A, B;". Spaces and comments stay in place.
fn sort_names(statement: &[Token], case_sensitive: bool) -> Vec<Token> {
    let mut names = Vec::new();
    let mut name: Option<(usize, usize)> = None;
    for (i, t) in statement.iter().enumerate() {
        if is_name(t) {
            name = Some((name.map_or(i, |(from, _)| from), i + 1));
        } else if ends_names(t) || t.is(Kind::Punct, b",") {
            names.extend(name.take());
            if t.value == b"{" {
                break;
            }
        }
    }
    let mut sorted: Vec<&[Token]> = names
        .iter()
        .map(|&(from, to)| &statement[from..to])
        .collect();
    sorted.sort_by_cached_key(|name| sort_key(name, case_sensitive));
    let mut out = Vec::with_capacity(statement.len());
    let mut kept_from = 0;
    for (&(from, to), name) in names.iter().zip(sorted) {
        out.extend_from_slice(&statement[kept_from..from]);
        out.extend_from_slice(name);
        kept_from = to;
    }
    out.extend_from_slice(&statement[kept_from..]);
    out
}
