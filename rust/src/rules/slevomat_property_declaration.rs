use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::class_statements::{StatementKind, class_statements, is_member_modifier};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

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
