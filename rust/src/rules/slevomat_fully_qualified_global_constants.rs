use super::native_constant_invocation::is_declared;
use crate::calls::{is_name, is_namespace_operator, punct, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::imports::Imports;
use crate::json::Value;
use crate::option_values::string_list;
use crate::stream::Stream;

/// Adds a leading "\" to global constants in a namespace: to the included ones
/// when there are any, and to none of the excluded ones.
#[derive(Clone, Default)]
pub struct FullyQualifiedGlobalConstants {
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

impl Fixer for FullyQualifiedGlobalConstants {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/FullyQualifiedGlobalConstantsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        if let Some(names) = string_list(options, "include") {
            rule.include = names;
        }
        if let Some(names) = string_list(options, "exclude") {
            rule.exclude = names;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let has_namespace = (0..s.len())
            .any(|i| s.is_keyword(Some(i), b"namespace") && !is_namespace_operator(s, i));
        let opens_group =
            |i: usize| s.is_punct(Some(i), b"{") && s.is_punct(s.prev_meaningful(i), b"\\");
        if !has_namespace || (0..s.len()).any(opens_group) {
            return false;
        }
        let imports = Imports::find(s);
        let imported = imports.parse(s);
        let hooks = property_hooks(s);
        let mut constants = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if let Some(end) = s.attribute_end(i) {
                i = end;
            } else if s.is_keyword(Some(i), b"use") && !s.is_punct(s.next_meaningful(i), b"(") {
                // names of imports and traits
                i = s.next_punct(i, &[b";", b"{"]).unwrap_or(s.len());
                if s.is_punct(Some(i), b"{") {
                    i = s.match_forward(i).unwrap_or(s.len());
                }
            } else if is_name(s, i)
                && !is_literal(&s.at(i).value)
                && !s.is_punct(s.prev_meaningful(i), b"\\")
                && !is_cast(s, i)
                && !s.prev_meaningful(i).is_some_and(|p| is_name(s, p))
                && !s.next_meaningful(i).is_some_and(|n| is_name(s, n))
                // "declare(strict_types=1)"
                && !s.is_punct(s.next_meaningful(i), b"=")
                && !hooks.contains(&i)
                && imports.is_constant_invocation(s, i)
            {
                let name = &s.at(i).value;
                // the "\" would name another constant
                let is_other = imported
                    .iter()
                    .any(|import| import.constant() == Some(name) && import.full_name() != name)
                    || is_declared(s, name);
                let lists = |names: &[String]| names.iter().any(|n| n.as_bytes() == &name[..]);
                let is_left_out =
                    (!self.include.is_empty() && !lists(&self.include)) || lists(&self.exclude);
                if !is_other && !is_left_out {
                    constants.push(i);
                }
            }
            i += 1;
        }
        for &i in constants.iter().rev() {
            s.insert_at(i, punct(b"\\"));
        }
        if !constants.is_empty() {
            relex(s);
        }
        !constants.is_empty()
    }
}

/// "(int)", also after the ")" of another cast.
fn is_cast(s: &Stream, i: usize) -> bool {
    s.at(i).names_cast_type()
        && s.is_punct(s.prev_meaningful(i), b"(")
        && s.is_punct(s.next_meaningful(i), b")")
}

/// The "get" and "set" that name a property hook.
fn property_hooks(s: &Stream) -> Vec<usize> {
    let mut hooks = Vec::new();
    for open in 0..s.len() {
        if !s.is_punct(Some(open), b"{") || !s.opens_property_hooks(open, true) {
            continue;
        }
        let close = s.match_forward(open).unwrap_or(s.len());
        let mut i = open + 1;
        while i < close {
            if let Some(end) = s.attribute_end(i) {
                i = end;
            } else if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
                i = s.match_forward(i).unwrap_or(close);
            } else if is_hook_name(s, i) {
                hooks.push(i);
            }
            i += 1;
        }
    }
    hooks
}

/// "get" and "set" before the body of the hook, not in it.
fn is_hook_name(s: &Stream, i: usize) -> bool {
    let name = &s.at(i).value;
    (name.eq_ignore_ascii_case(b"get") || name.eq_ignore_ascii_case(b"set"))
        && s.is_any_punct(s.next_meaningful(i), &[b"=>", b"{", b"(", b";"])
        && !s.is_punct(s.prev_meaningful(i), b"=>")
}

fn is_literal(name: &[u8]) -> bool {
    matches!(
        name.to_ascii_lowercase().as_slice(),
        b"true" | b"false" | b"null" | b"exit" | b"die"
    )
}
