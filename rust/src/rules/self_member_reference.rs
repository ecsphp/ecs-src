use super::class_keyword_remove::namespace_name;
use crate::calls::relex;
use crate::class_statements::is_closure;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Uses self for members of the own class: "Foo::BAR" to "self::BAR", and no space around "::".
pub struct SelfMemberReference;

impl Fixer for SelfMemberReference {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\SelfMemberReferenceSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Classes/SelfMemberReferenceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (colons, class) in references(s) {
            changed |= fix_reference(s, colons, class);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "::" in the body of a named class, each with its class. One in a closure
/// or an anonymous class has none.
fn references(s: &Stream) -> Vec<(usize, usize)> {
    enum Scope {
        Class(usize),
        Other,
        Transparent,
    }
    let mut out = Vec::new();
    let mut scopes = Vec::new();
    for i in code_tokens(s) {
        if s.is_punct(Some(i), b"{") {
            scopes.push(match s.brace_owner(i) {
                Some(owner) if s.is_keyword(Some(owner), b"class") => {
                    if s.is_anonymous_class(owner) {
                        Scope::Other
                    } else {
                        Scope::Class(owner)
                    }
                }
                Some(owner) if is_closure(s, owner) => Scope::Other,
                _ => Scope::Transparent,
            });
        } else if s.is_punct(Some(i), b"}") {
            scopes.pop();
        } else if s.is_punct(Some(i), b"::")
            && let Some(Scope::Class(class)) = scopes
                .iter()
                .rfind(|scope| !matches!(scope, Scope::Transparent))
        {
            out.push((i, *class));
        }
    }
    out
}

fn fix_reference(s: &mut Stream, colons: usize, class: usize) -> bool {
    let mut changed = false;
    if let Some(name) = s.prev_meaningful(colons)
        && s.kind(name) == Kind::Ident
        && !s.is_member_name(name)
    {
        let start = name_start(s, name);
        if start == name && s.at(name).value.eq_ignore_ascii_case(b"self") {
            if s.at(name).value != b"self" {
                s.set_value(name, b"self");
                changed = true;
            }
        } else if names_class(s, start, name, class) && !forwards(s, colons, class) {
            for i in start..name {
                s.set_value(i, b"");
            }
            s.set_value(name, b"");
            s.set_value(colons, b"self::");
            changed = true;
        }
    }
    for i in [colons + 1, colons - 1] {
        if s.is_phpcs_space(i) {
            // the space between the removed name and "::" stays
            if i < colons && s.at(colons).value == b"self::" {
                continue;
            }
            let v = s.at(i).value.to_vec();
            let keeps_break = s.at(i - 1).is_line_comment();
            let kept = v.iter().position(|&c| c == b'\n').filter(|_| keeps_break);
            s.set_value(i, &v[..kept.map_or(0, |p| p + 1)]);
            changed = true;
        }
    }
    changed
}

/// The first token of the qualified name that ends at i.
fn name_start(s: &Stream, i: usize) -> usize {
    let mut start = i;
    while start > 0 && s.is_punct(Some(start - 1), b"\\") {
        start -= 1;
        if start > 0 && matches!(s.kind(start - 1), Kind::Ident | Kind::Keyword) {
            start -= 1;
        }
    }
    start
}

fn names_class(s: &Stream, start: usize, name: usize, class: usize) -> bool {
    let namespace = (0..class)
        .rev()
        .filter(|&i| s.is_keyword(Some(i), b"namespace"))
        .find(|&i| !s.is_punct(Some(i + 1), b"\\"))
        .map_or(Vec::new(), |i| namespace_name(s, i));
    let Some(class_name) = s.next_meaningful(class) else {
        return false;
    };
    let written: Vec<u8> = s.tokens()[start..=name]
        .iter()
        .flat_map(|t| t.value.iter().copied())
        .collect();
    let prefix = if namespace.is_empty() {
        Vec::new()
    } else {
        [b"\\", namespace.as_slice()].concat()
    };
    let full = if s.is_keyword(Some(start), b"namespace") {
        [&prefix, &written[b"namespace".len()..]].concat()
    } else if written.starts_with(b"\\") {
        written
    } else {
        [&prefix, &b"\\"[..], &written].concat()
    };
    full == [&prefix, &b"\\"[..], &s.at(class_name).value].concat()
}

/// "self::create()" passes on the class that "static" stands for, "Foo::create()"
/// does not. Only in a final class these are the same.
fn forwards(s: &Stream, colons: usize, class: usize) -> bool {
    let mut prev = s.prev_meaningful(class);
    while s.is_keyword(prev, b"readonly") {
        prev = prev.and_then(|p| s.prev_meaningful(p));
    }
    if s.is_keyword(prev, b"final") {
        return false;
    }
    let member = s.next_meaningful(colons);
    let after = member.and_then(|m| s.next_meaningful(m));
    s.is_any_punct(member, &[b"{", b"$"]) || s.is_punct(after, b"(")
}
