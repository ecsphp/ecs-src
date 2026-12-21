use crate::calls::{is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses DateTimeImmutable instead of DateTime.
pub struct DateTimeImmutable;

impl Fixer for DateTimeImmutable {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassUsage\DateTimeImmutableFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassUsage/DateTimeImmutableFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index()
            .has_any_word(&[b"datetime", b"date_create", b"date_create_from_format"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut is_in_namespace = false;
        let mut is_imported = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"namespace") {
                is_in_namespace = true;
            } else if is_in_namespace && s.is_keyword(Some(i), b"use") {
                let name = s
                    .next_meaningful(i)
                    .filter(|&n| s.at(n).value.eq_ignore_ascii_case(b"datetime"));
                if let Some(after) = name.and_then(|name| s.next_meaningful(name)) {
                    is_imported |= s.is_punct(Some(after), b";");
                    i = after;
                }
            } else if s.kind(i) == Kind::Ident && !s.is_keyword(s.prev_meaningful(i), b"function") {
                let name = s.at(i).value.to_ascii_lowercase();
                let immutable: Option<&[u8]> = match name.as_slice() {
                    b"date_create" => Some(b"date_create_immutable"),
                    b"date_create_from_format" => Some(b"date_create_immutable_from_format"),
                    _ => None,
                };
                if let Some(immutable) = immutable.filter(|_| is_global_call(s, i)) {
                    s.set_value(i, immutable);
                    changed = true;
                } else if name == b"datetime" {
                    let usage = usage(s, i);
                    let is_unqualified = usage == Usage::Unqualified;
                    if usage == Usage::Qualified
                        || (is_unqualified && (is_imported || !is_in_namespace))
                    {
                        s.set_value(i, b"DateTimeImmutable");
                        if is_unqualified && is_in_namespace {
                            s.insert_at(i, punct(b"\\"));
                            i += 1;
                        }
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed
    }
}

#[derive(PartialEq, Eq)]
enum Usage {
    /// "DateTime"
    Unqualified,
    /// "\DateTime"
    Qualified,
    /// A member, a constant of the class or another class
    Other,
}

fn usage(s: &Stream, i: usize) -> Usage {
    let member = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"::"))
        .and_then(|n| s.next_meaningful(n))
        .filter(|&member| s.kind(member) == Kind::Ident);
    if let Some(member) = member
        && !s.is_punct(s.next_meaningful(member), b"(")
    {
        return Usage::Other;
    }
    let before = s.prev_meaningful(i);
    if s.is_punct(before, b"\\") {
        let is_part = before
            .and_then(|slash| s.prev_meaningful(slash))
            .is_some_and(|p| s.kind(p) == Kind::Ident);
        return if is_part {
            Usage::Other
        } else {
            Usage::Qualified
        };
    }
    if s.is_any_punct(before, &[b"::", b"->", b"?->"]) {
        Usage::Other
    } else {
        Usage::Unqualified
    }
}
