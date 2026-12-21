use crate::calls::{ident, punct, scopes};
use crate::class_like::{MemberKind, body_members, body_open};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Renames constructors that are named like their class to __construct().
pub struct NoPhp4Constructor;

impl Fixer for NoPhp4Constructor {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\NoPhp4ConstructorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/NoPhp4ConstructorFixer.php")
    }

    fn priority(&self) -> i32 {
        75
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let classes: Vec<usize> = (0..s.len())
            .filter(|&i| s.is_keyword(Some(i), b"class") && !s.is_anonymous_class(i))
            .collect();
        if classes.is_empty() {
            return false;
        }
        let scopes = scopes(s);
        let mut changed = false;
        for class in classes {
            let is_in_namespace = scopes
                .iter()
                .any(|scope| !scope.is_global && (scope.start..=scope.end).contains(&class));
            let Some(name) = s.next_meaningful(class).filter(|_| !is_in_namespace) else {
                continue;
            };
            let Some(open) = body_open(s, class) else {
                continue;
            };
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            let name = s.at(name).value.to_vec();
            let has_parent = (class..open).any(|i| s.is_keyword(Some(i), b"extends"));
            changed |= fix_constructor(s, &name, open, has_parent);
            changed |= fix_parent_calls(s, class, open, close);
        }
        s.clear_empty_tokens();
        changed
    }
}

type Item<'a> = (Kind, &'a [u8]);

const CONSTRUCT: &[u8] = b"__construct";
const OPERATORS: [&[u8]; 2] = [b"->", b"?->"];

struct Method {
    /// With its docblock and the space before it
    start: usize,
    name: usize,
    /// The "{" and "}", when it is not abstract
    body: Option<(usize, usize)>,
    is_static: bool,
}

fn find_method(s: &Stream, open: usize, name: &[u8]) -> Option<Method> {
    let function = body_members(s, open).into_iter().find(|member| {
        let found = s.next_meaningful(member.index);
        member.kind == MemberKind::Method
            && found.is_some_and(|found| {
                s.at(found).value.eq_ignore_ascii_case(name)
                    && s.is_punct(s.next_meaningful(found), b"(")
            })
    })?;
    let mut is_static = false;
    let mut before = s.prev_meaningful(function.index)?;
    loop {
        if let Some(start) = s.attribute_start_of(before) {
            before = s.prev_meaningful(start)?;
        } else if s.kind(before) == Kind::Keyword {
            is_static |= s.is_keyword(Some(before), b"static");
            before = s.prev_meaningful(before)?;
        } else {
            break;
        }
    }
    let name = s.next_meaningful(function.index)?;
    let body = s
        .next_punct(name, &[b"{", b";"])
        .filter(|&open| s.is_punct(Some(open), b"{"));
    Some(Method {
        start: before + 1,
        name,
        body: body.and_then(|open| Some((open, s.match_forward(open)?))),
        is_static,
    })
}

fn fix_constructor(s: &mut Stream, class: &[u8], open: usize, has_parent: bool) -> bool {
    let Some(old) = find_method(s, open, class).filter(|method| !method.is_static) else {
        return false;
    };
    let Some(old_body) = old.body else {
        return false;
    };
    let Some(new) = find_method(s, open, CONSTRUCT) else {
        s.set_value(old.name, CONSTRUCT);
        if has_parent {
            fix_infinite_recursion(s, old_body);
        }
        return true;
    };
    let Some(new_body) = new.body else {
        return false;
    };
    let removed = if only_calls(s, old_body, CONSTRUCT, &old) {
        (old.start, old_body.1)
    } else if only_calls(s, new_body, class, &old) {
        s.set_value(old.name, CONSTRUCT);
        (new.start, new_body.1)
    } else {
        return false;
    };
    for i in removed.0..=removed.1 {
        s.clear(i);
    }
    true
}

/// The body is "{ $this->name($a, $b); }" with the parameters of the method.
fn only_calls(s: &Stream, body: (usize, usize), name: &[u8], method: &Method) -> bool {
    let end = method.body.map_or(method.name, |(open, _)| open);
    let mut arguments: Vec<Item> = Vec::new();
    for t in &s.tokens()[method.name..end] {
        if t.kind == Kind::Variable {
            if !arguments.is_empty() {
                arguments.push((Kind::Punct, b","));
            }
            arguments.push((Kind::Variable, &t.value));
        }
    }
    OPERATORS.iter().any(|operator| {
        let mut items: Vec<Item> = vec![
            (Kind::Punct, b"{"),
            (Kind::Variable, b"$this"),
            (Kind::Punct, operator),
            (Kind::Ident, name),
            (Kind::Punct, b"("),
        ];
        items.extend(&arguments);
        items.extend([
            (Kind::Punct, &b")"[..]),
            (Kind::Punct, b";"),
            (Kind::Punct, b"}"),
        ]);
        find_sequence(s, &items, body.0, body.1).is_some_and(|found| found[0] == body.0)
    })
}

/// The renamed constructor called the one of its parent.
fn fix_infinite_recursion(s: &mut Stream, body: (usize, usize)) {
    for operator in OPERATORS {
        let call: [Item; 3] = [
            (Kind::Variable, b"$this"),
            (Kind::Punct, operator),
            (Kind::Ident, CONSTRUCT),
        ];
        while let Some(found) = find_sequence(s, &call, body.0, body.1) {
            call_parent(s, &found);
        }
    }
}

fn fix_parent_calls(s: &mut Stream, class: usize, open: usize, close: usize) -> bool {
    let Some(parent) = (class..open)
        .find(|&i| s.is_keyword(Some(i), b"extends"))
        .and_then(|extends| s.next_meaningful(extends))
        .filter(|&parent| s.kind(parent) == Kind::Ident)
    else {
        return false;
    };
    let parent = s.at(parent).value.to_vec();
    let calls: [[Item; 4]; 4] = [
        (Kind::Ident, &b"parent"[..], &b"::"[..]),
        (Kind::Ident, &parent, b"::"),
        (Kind::Variable, b"$this", b"->"),
        (Kind::Variable, b"$this", b"?->"),
    ]
    .map(|(kind, object, operator)| {
        [
            (kind, object),
            (Kind::Punct, operator),
            (Kind::Ident, &parent),
            (Kind::Punct, b"("),
        ]
    });
    let mut changed = false;
    for call in calls {
        while let Some(found) = find_sequence(s, &call, open, close) {
            call_parent(s, &found);
            s.set_value(found[2], CONSTRUCT);
            changed = true;
        }
    }
    changed
}

fn call_parent(s: &mut Stream, call: &[usize]) {
    s.set(call[0], ident(b"parent"));
    s.set(call[1], punct(b"::"));
}

/// The first place where the items follow each other, trivia aside.
fn find_sequence(s: &Stream, items: &[Item], start: usize, end: usize) -> Option<Vec<usize>> {
    (start..=end).find_map(|first| {
        let mut found = Vec::new();
        let mut next = Some(first);
        for &(kind, value) in items {
            let i = next.filter(|&i| i <= end)?;
            let t = s.at(i);
            let is_same = match kind {
                Kind::Ident => t.value.eq_ignore_ascii_case(value),
                _ => t.value == value,
            };
            if t.kind != kind || !is_same {
                return None;
            }
            found.push(i);
            next = s.next_meaningful(i);
        }
        Some(found)
    })
}
