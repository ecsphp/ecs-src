//! The members of classes, interfaces, traits and enums, like
//! TokensAnalyzer::getClassyElements.

use crate::stream::Stream;
use crate::token::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberKind {
    Const,
    Method,
    Property,
    PromotedProperty,
}

/// A member, at its "const" or "function" keyword or its variable.
#[derive(Clone, Copy)]
pub struct Member {
    pub index: usize,
    pub kind: MemberKind,
}

/// What a token before a member declares about it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModifierRole {
    /// "abstract" or "final"
    Inheritance,
    Visibility,
    /// "private(set)"
    SetVisibility,
    Static,
    Readonly,
    Type,
    Reference,
}

/// The members of every class-like, in source order.
pub fn members(s: &Stream) -> Vec<Member> {
    let mut out: Vec<Member> = (0..s.len())
        .filter(|&i| s.is_class_like(i))
        .filter_map(|i| body_open(s, i))
        .flat_map(|open| body_members(s, open))
        .collect();
    out.sort_by_key(|member| member.index);
    out
}

/// The "{" of the class-like whose keyword is given.
pub fn body_open(s: &Stream, keyword: usize) -> Option<usize> {
    let mut j = keyword;
    while j + 1 < s.len() {
        j += 1;
        if s.kind(j) != Kind::Punct {
            continue;
        }
        match s.at(j).value.as_slice() {
            // the arguments of an anonymous class
            b"(" => j = s.match_forward(j).unwrap_or(j),
            b"{" => return Some(j),
            b";" | b")" | b"}" => return None,
            _ => {}
        }
    }
    None
}

/// For each token the keyword of the class-like whose "self" it can use.
pub fn owners(s: &Stream) -> Vec<Option<usize>> {
    let mut owners = Vec::with_capacity(s.len());
    // the owner inside each open brace, and whether it is the body of a class
    let mut scopes: Vec<(Option<usize>, bool)> = Vec::new();
    for i in 0..s.len() {
        if s.is_punct(Some(i), b"}") {
            scopes.pop();
        }
        let (current, in_body) = scopes.last().copied().unwrap_or_default();
        owners.push(current);
        if !s.is_punct(Some(i), b"{") {
            continue;
        }
        let keyword = s.brace_owner(i);
        let is_body = keyword.is_some_and(|k| s.is_class_like(k));
        // a function with a name in a method has no class
        let is_nested = !in_body
            && s.is_keyword(keyword, b"function")
            && keyword
                .and_then(|k| s.next_meaningful(k))
                .is_some_and(|name| !s.is_any_punct(Some(name), &[b"(", b"&"]));
        let owner = if is_body {
            keyword
        } else {
            current.filter(|_| !is_nested)
        };
        scopes.push((owner, is_body));
    }
    owners
}

/// The members of the body opened at open, without those of nested classes.
pub fn body_members(s: &Stream, open: usize) -> Vec<Member> {
    s.match_forward(open)
        .map_or(Vec::new(), |close| members_until(s, open, close))
}

/// Like body_members, for a body that ends at close.
pub fn members_until(s: &Stream, open: usize, close: usize) -> Vec<Member> {
    let mut out = Vec::new();
    let (mut braces, mut parens) = (0, 0);
    let mut k = open;
    while k + 1 < close {
        k += 1;
        let t = s.at(k);
        match t.kind {
            Kind::AttributeStart if braces == 0 => k = s.attribute_end(k).unwrap_or(k),
            Kind::Punct => match t.value.as_slice() {
                b"{" => braces += 1,
                b"}" => braces -= 1,
                b"(" => parens += 1,
                b")" => parens -= 1,
                _ => {}
            },
            _ if braces > 0 => {}
            Kind::Variable if parens == 0 => out.push(Member {
                index: k,
                kind: MemberKind::Property,
            }),
            Kind::Keyword if t.value.eq_ignore_ascii_case(b"const") => out.push(Member {
                index: k,
                kind: MemberKind::Const,
            }),
            Kind::Keyword if t.value.eq_ignore_ascii_case(b"function") => {
                let mut name = s.next_meaningful(k);
                if s.is_punct(name, b"(") {
                    continue;
                }
                out.push(Member {
                    index: k,
                    kind: MemberKind::Method,
                });
                if s.is_punct(name, b"&") {
                    name = name.and_then(|n| s.next_meaningful(n));
                }
                if let Some(name) = name
                    && s.at(name).value.eq_ignore_ascii_case(b"__construct")
                {
                    out.extend(promoted_properties(s, name));
                }
            }
            _ => {}
        }
    }
    out
}

/// The parameters of the constructor named at name that have a modifier.
fn promoted_properties(s: &Stream, name: usize) -> Vec<Member> {
    let mut out: Vec<Member> = Vec::new();
    let Some(open) = s
        .next_meaningful(name)
        .filter(|&open| s.is_punct(Some(open), b"("))
    else {
        return out;
    };
    let close = s.match_forward(open).unwrap_or(open);
    for k in open + 1..close {
        let is_modifier = s.kind(k) == Kind::Keyword
            && matches!(
                modifier_role(s, k, true),
                Some(
                    ModifierRole::Visibility | ModifierRole::SetVisibility | ModifierRole::Readonly
                )
            )
            || s.is_keyword(Some(k), b"final");
        if !is_modifier || s.is_keyword(Some(k), b"var") {
            continue;
        }
        let variable = (k + 1..s.len()).find(|&v| s.kind(v) == Kind::Variable);
        if let Some(index) = variable.filter(|&v| out.last().is_none_or(|last| last.index != v)) {
            out.push(Member {
                index,
                kind: MemberKind::PromotedProperty,
            });
        }
    }
    out
}

/// What the token at j says about the member after it; None ends its modifiers.
pub fn modifier_role(s: &Stream, j: usize, is_property: bool) -> Option<ModifierRole> {
    let t = s.at(j);
    match t.kind {
        Kind::Keyword => match t.value.to_ascii_lowercase().as_slice() {
            b"abstract" | b"final" => Some(ModifierRole::Inheritance),
            b"static" => Some(ModifierRole::Static),
            b"readonly" => Some(ModifierRole::Readonly),
            b"public(set)" | b"protected(set)" | b"private(set)" => {
                Some(ModifierRole::SetVisibility)
            }
            b"public" | b"protected" | b"private" | b"var" => Some(ModifierRole::Visibility),
            b"array" if is_property => Some(ModifierRole::Type),
            _ => None,
        },
        Kind::Ident if is_property => Some(ModifierRole::Type),
        Kind::Punct => match t.value.as_slice() {
            b"&" => {
                let joins_types = is_property
                    && s.next_meaningful(j).is_some_and(|n| {
                        s.kind(n) != Kind::Variable && !s.is_punct(Some(n), b"...")
                    });
                Some(if joins_types {
                    ModifierRole::Type
                } else {
                    ModifierRole::Reference
                })
            }
            b"\\" | b"?" | b"|" if is_property => Some(ModifierRole::Type),
            b"(" | b")" if is_property && groups_intersection(s, j) => Some(ModifierRole::Type),
            _ => None,
        },
        _ => None,
    }
}

/// The "(" or ")" at j is around the "A&B" of "(A&B)|C".
fn groups_intersection(s: &Stream, j: usize) -> bool {
    let pair = if s.is_punct(Some(j), b"(") {
        s.match_forward(j).map(|close| (j, close))
    } else {
        s.match_backward(j).map(|open| (open, j))
    };
    let Some((open, close)) = pair else {
        return false;
    };
    (open + 1..close).all(|k| {
        matches!(s.kind(k), Kind::Ident | Kind::Whitespace)
            || s.is_punct(Some(k), b"&")
            || s.is_punct(Some(k), b"\\")
    }) && (s.is_punct(s.prev_meaningful(open), b"|") || s.is_punct(s.next_meaningful(close), b"|"))
}
