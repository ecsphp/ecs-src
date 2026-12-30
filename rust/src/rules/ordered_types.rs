use crate::analysis::TypeOwner;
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
            changed |= sort_members(o, s, start, end);
            // PHP-CS-Fixer sorts a type once, at its first glue
            i = end;
        }
        i += 1;
    }
    changed
}

/// First and last token of the declared type that the glue at i is in.
fn type_around(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let (first, last, owner) = s.declared_type(i)?;
    (owner != TypeOwner::Constant).then_some((first, last))
}

/// A type between two glues: its name to sort by, and its tokens.
#[derive(Clone)]
struct Member {
    name: Vec<u8>,
    tokens: Vec<Token>,
}

/// Leaves a type with comments alone, as PHP-CS-Fixer would remove them.
fn sort_members(o: &Options, s: &mut Stream, start: usize, end: usize) -> bool {
    let tokens = &s.tokens()[start..=end];
    if tokens.iter().any(Token::is_comment) {
        return false;
    }
    let tokens: Vec<Token> = tokens
        .iter()
        .filter(|t| t.kind != Kind::Whitespace)
        .cloned()
        .collect();
    let glue: &[u8] = if tokens.iter().any(|t| t.is(Kind::Punct, b"|")) {
        b"|"
    } else {
        b"&"
    };
    let members: Vec<Member> = split_members(&tokens, glue);
    let mut sorted: Vec<Member> = members.iter().map(|member| sort_group(o, member)).collect();
    sort(o, &mut sorted);
    if sorted
        .iter()
        .map(|m| &m.name)
        .eq(members.iter().map(|m| &m.name))
    {
        return false;
    }
    let sorted: Vec<Vec<Token>> = sorted.into_iter().map(|member| member.tokens).collect();
    s.replace_range(start, end, sorted.join(&Token::new(Kind::Punct, glue)));
    true
}

fn split_members(tokens: &[Token], glue: &[u8]) -> Vec<Member> {
    tokens
        .split(|t| t.is(Kind::Punct, glue))
        .map(|tokens| Member {
            name: tokens.iter().flat_map(|t| t.value.clone()).collect(),
            tokens: tokens.to_vec(),
        })
        .collect()
}

/// Sorts the types in "(A&B)".
fn sort_group(o: &Options, member: &Member) -> Member {
    let [open, inner @ .., close] = member.tokens.as_slice() else {
        return member.clone();
    };
    if !open.is(Kind::Punct, b"(") {
        return member.clone();
    }
    let mut types = split_members(inner, b"&");
    sort(o, &mut types);
    let glue = Token::new(Kind::Punct, b"&");
    let types: Vec<Vec<Token>> = types.into_iter().map(|member| member.tokens).collect();
    let mut tokens = vec![open.clone()];
    tokens.extend(types.join(&glue));
    tokens.push(close.clone());
    Member {
        name: tokens.iter().flat_map(|t| t.value.clone()).collect(),
        tokens,
    }
}

fn sort(o: &Options, members: &mut [Member]) {
    // the name without the leading "\\", and without the "(" of a group
    let bare = |member: &Member| {
        let name = member.name.as_slice();
        let name = name.strip_prefix(b"(").unwrap_or(name);
        let name = name.strip_suffix(b")").unwrap_or(name);
        name.strip_prefix(b"\\").unwrap_or(name).to_vec()
    };
    if o.sorts {
        members.sort_by_key(|member| {
            let name = bare(member);
            if o.case_sensitive {
                name
            } else {
                name.to_ascii_lowercase()
            }
        });
    }
    let is_null = |member: &Member| bare(member).eq_ignore_ascii_case(b"null");
    match o.null {
        Null::First => members.sort_by_key(|member| !is_null(member)),
        Null::Last => members.sort_by_key(is_null),
        Null::Keep => {}
    }
}
