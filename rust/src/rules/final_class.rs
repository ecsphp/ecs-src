use super::class_keyword_remove::namespace_name;
use super::final_internal_class::{EXCLUDED, attribute_names, tags};
use crate::calls::{Scope, scopes, space};
use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::has_modifier;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use std::cell::OnceCell;

/// Makes classes final, except for entities and classes that others in the file extend.
pub struct FinalClass;

impl Fixer for FinalClass {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\FinalClassFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/FinalClassFixer.php")
    }

    fn priority(&self) -> i32 {
        67
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"class")
                && !s
                    .next_meaningful(i)
                    .is_some_and(|n| s.is_named_argument_colon(n))
                && !s.is_anonymous_class(i)
                && !has_modifier(s, i, b"final")
                && !has_modifier(s, i, b"abstract")
                && !is_entity(s, i)
                && !is_extended(s, i)
            {
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"final"), space()]);
                changed = true;
            }
        }
        changed
    }
}

/// The attributes or the docblock mark an entity, or no docblock can be read.
fn is_entity(s: &Stream, class: usize) -> bool {
    let (mut has_tags, mut has_unreadable) = (false, false);
    let mut before = s.prev_non_whitespace(class);
    while let Some(i) = before {
        let mut start = i;
        let names = match s.kind(i) {
            Kind::AttributeEnd => {
                start = s.attribute_start_of(i).unwrap_or(i);
                attribute_names(s, start, i)
            }
            Kind::DocComment if Docblock::parse(&s.at(i).value).is_some() => tags(&s.at(i).value),
            kind @ (Kind::DocComment | Kind::Comment) => {
                has_unreadable |= kind == Kind::DocComment;
                before = s.prev_non_whitespace(i);
                continue;
            }
            _ if s.is_keyword(before, b"readonly") => {
                before = s.prev_non_whitespace(i);
                continue;
            }
            _ => break,
        };
        if names.iter().any(|name| EXCLUDED.contains(&&name[..])) {
            return true;
        }
        has_tags = true;
        before = s.prev_non_whitespace(start);
    }
    has_unreadable && !has_tags
}

/// Another class of the file has the class as its parent.
pub(super) fn is_extended(s: &Stream, class: usize) -> bool {
    let Some(name) = s.next_meaningful(class).map(|name| &s.at(name).value) else {
        return false;
    };
    let is_in = |scope: &&Scope| (scope.start..=scope.end).contains(&class);
    let namespace = OnceCell::new();
    let mut parents = (0..s.len()).filter(|&i| s.is_keyword(Some(i), b"extends"));
    parents.any(|i| {
        let parent: Vec<u8> = s.tokens()[i + 1..]
            .iter()
            .filter(|t| !t.is_trivia())
            .take_while(|t| t.kind == Kind::Ident || t.is(Kind::Punct, b"\\"))
            .flat_map(|t| t.value.iter().copied())
            .collect();
        let Some(full) = parent.strip_prefix(b"\\") else {
            return parent.eq_ignore_ascii_case(name);
        };
        let namespace: &Vec<u8> = namespace.get_or_init(|| {
            let scopes = scopes(s);
            let scope = scopes.iter().find(is_in);
            scope.map_or(Vec::new(), |scope| namespace_name(s, scope.start))
        });
        let name = [namespace, &b"\\"[..], name].concat();
        full.eq_ignore_ascii_case(name.strip_prefix(b"\\").unwrap_or(&name))
    })
}
