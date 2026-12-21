use std::collections::HashMap;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::Imports;
use crate::stream::Stream;
use crate::token::Kind;

/// Fully qualified names, each with its fully qualified alternative or None.
type Forbidden = HashMap<Vec<u8>, Option<Vec<u8>>>;

/// Replaces forbidden classes, parents, interfaces and traits with their
/// configured alternatives. Without options it changes nothing.
#[derive(Clone, Default)]
pub struct ForbiddenClasses {
    classes: Forbidden,
    extends: Forbidden,
    interfaces: Forbidden,
    traits: Forbidden,
}

impl Fixer for ForbiddenClasses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\ForbiddenClassesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/ForbiddenClassesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        let option = |key: &str, default: &Forbidden| match options.get(key) {
            Some(Value::Object(items)) => items
                .iter()
                .filter_map(|(name, alternative)| {
                    let alternative = normalize(alternative.as_str().unwrap_or(""));
                    Some((normalize(name)?, alternative))
                })
                .collect(),
            _ => default.clone(),
        };
        configured.classes = option("forbiddenClasses", &self.classes);
        configured.extends = option("forbiddenExtends", &self.extends);
        configured.interfaces = option("forbiddenInterfaces", &self.interfaces);
        configured.traits = option("forbiddenTraits", &self.traits);
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let lists = [&self.classes, &self.extends, &self.interfaces, &self.traits];
        if lists.iter().all(|list| list.is_empty()) {
            return false;
        }
        fix_file(s, |f| self.process(f))
    }
}

/// normalizeInputOption: a fully qualified name, None for none.
fn normalize(name: &str) -> Option<Vec<u8>> {
    if name.is_empty() || name.eq_ignore_ascii_case("null") {
        return None;
    }
    let root = if name.starts_with('\\') { "" } else { "\\" };
    Some(format!("{root}{name}").into_bytes())
}

impl ForbiddenClasses {
    fn process(&self, f: &PhpcsFixer) {
        let imports = Imports::new(f);
        let n = f.len();
        for i in 0..n {
            let is_new = f.is_keyword(i, b"new");
            let is_extends = f.is_keyword(i, b"extends");
            let is_implements = f.is_keyword(i, b"implements");
            let is_use = f.is_keyword(i, b"use");
            let matches = (!self.classes.is_empty() && (is_new || f.is(i, b"::")))
                || (!self.extends.is_empty() && is_extends)
                || (!self.interfaces.is_empty() && is_implements)
                || (!self.traits.is_empty() && is_use);
            if !matches {
                continue;
            }
            if is_implements || (is_use && is_trait_use(f, i)) {
                let end = (i..n).find(|&j| f.is_any(j, &[b";", b"{"])).unwrap_or(n);
                let refs = references(f, &imports, i as isize, end);
                if is_implements {
                    check(f, &refs, &self.interfaces, true);
                } else {
                    // upstream does not fix a trait use with aliases
                    check(f, &refs, &self.traits, end >= n || !f.is(end, b"{"));
                }
            } else if is_new || is_extends {
                let end = (i + 1..n)
                    .find(|&j| !f.is_name(j) && !f.is_empty(j))
                    .unwrap_or(n);
                let refs = references(f, &imports, i as isize, end);
                let forbidden = if is_new { &self.classes } else { &self.extends };
                check(f, &refs, forbidden, true);
            } else if f.is(i, b"::") && !in_trait_use_block(f, i) {
                let start = (0..i)
                    .rev()
                    .find(|&j| !f.is_name(j) && !f.is_empty(j))
                    .map_or(-1, |j| j as isize);
                let refs = references(f, &imports, start, i);
                check(f, &refs, &self.classes, true);
            }
        }
    }
}

/// getAllReferences: the names after start while the search is before end.
/// Like upstream, the search for the next name is not bounded by end.
fn references(
    f: &PhpcsFixer,
    imports: &Imports,
    start: isize,
    end: usize,
) -> Vec<(Vec<u8>, usize)> {
    let mut refs = Vec::new();
    let mut start = (start + 1) as usize;
    while start < end {
        let Some(at) = (start..f.len()).find(|&j| f.is_name(j) || f.is_class_keyword(j)) else {
            break;
        };
        if !f.is_class_keyword(at) {
            let content = f.content(at);
            let lower = content.to_ascii_lowercase();
            if !matches!(lower.as_slice(), b"" | b"self" | b"parent" | b"static") {
                refs.push((imports.resolve_class_name(start, content), at));
            }
        }
        start = at + 1;
    }
    refs
}

fn check(f: &PhpcsFixer, refs: &[(Vec<u8>, usize)], forbidden: &Forbidden, fixable: bool) {
    if !fixable {
        return;
    }
    for (name, at) in refs {
        if let Some(Some(alternative)) = forbidden.get(name) {
            f.changeset(|| f.change(*at, *at, alternative));
        }
    }
}

/// The "{" of a trait use's block ("use A, B { A::x insteadof B; }").
fn is_trait_use_block(f: &PhpcsFixer, open: usize) -> bool {
    let before = (0..open)
        .rev()
        .find(|&j| !f.is_empty(j) && !f.is_name(j) && !f.is(j, b","));
    f.is_keyword(before, b"use")
}

/// The innermost "{" around the "::" at i opens a trait use's block.
fn in_trait_use_block(f: &PhpcsFixer, i: usize) -> bool {
    let open = f.around(i).find(|&open| f.is(open, b"{"));
    open.is_some_and(|open| is_trait_use_block(f, open))
}

/// The keyword that the "{" or "}" at i belongs to, the "use" of a trait too.
fn scope_condition(f: &PhpcsFixer, i: usize) -> Option<usize> {
    let open = if f.is(i, b"}") { f.partner(i)? } else { i };
    if is_trait_use_block(f, open) {
        return (0..open).rev().find(|&j| f.is_keyword(j, b"use"));
    }
    f.brace_owner(open)
}

/// UseStatementHelper::isTraitUse.
fn is_trait_use(f: &PhpcsFixer, at: usize) -> bool {
    let Some(next) = f.next_effective(at + 1).filter(|&next| !f.is(next, b"(")) else {
        return false;
    };
    let next = f.orig(next).to_ascii_lowercase();
    if matches!(next.as_slice(), b"function" | b"const") {
        return false;
    }
    let mut prev = None;
    for j in (0..=at).rev() {
        let is_open_tag = f.kind(j) == Kind::OpenTag && !f.orig(j).starts_with(b"<?=");
        if is_open_tag || f.is_any_keyword(j, &[b"declare", b"namespace"]) {
            return false;
        }
        if f.is_any(j, &[b"{", b"}"]) {
            prev = Some(j);
            break;
        }
    }
    let Some(prev) = prev else {
        return false;
    };
    let Some(condition) = scope_condition(f, prev) else {
        return false;
    };
    if f.is(prev, b"{") && f.is_class_like(condition) {
        return true;
    }
    if f.is_keyword(condition, b"use") {
        return true;
    }
    f.is_keyword(condition, b"function") && in_class(f, at)
}

/// ClassHelper::getClassPointer finds a class.
fn in_class(f: &PhpcsFixer, i: usize) -> bool {
    f.around(i).any(|open| {
        f.is(open, b"{")
            && f.brace_owner(open)
                .is_some_and(|owner| f.is_class_like(owner))
    })
}
