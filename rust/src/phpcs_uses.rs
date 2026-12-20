//! The imports of a file as Slevomat sees them, port of the helpers in blink's
//! `slevomat_namespaces_uses.go`.

use crate::phpcs_file::PhpcsFile;
use crate::token::Kind;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImportKind {
    Class,
    Function,
    Const,
}

#[derive(Clone)]
pub struct Import {
    /// The "use".
    pub at: usize,
    pub kind: ImportKind,
    /// Without the first "\".
    pub full_name: Vec<u8>,
    /// What the file calls it.
    pub name: Vec<u8>,
}

pub fn last_part(name: &[u8]) -> &[u8] {
    name.rsplit(|&c| c == b'\\').next().unwrap_or(name)
}

/// The imports of each namespace. When a name is imported twice, the later import
/// takes the place of the first.
pub fn imports(f: &PhpcsFile) -> Vec<Vec<Import>> {
    let is_anchor = |i: usize| f.kind(i) == Kind::OpenTag || f.is_keyword(i, b"namespace");
    let Some(first) = f.find(0..f.len(), is_anchor) else {
        return Vec::new();
    };
    let mut anchor = first;
    let mut groups: Vec<(usize, Vec<Import>)> = Vec::new();
    let mut i = first;
    while i + 1 < f.len() {
        i += 1;
        if f.is_class_like(i) && !f.is_keyword(f.prev_code(i), b"new") {
            i = f.scope_closer(i).filter(|&end| end > i).unwrap_or(i);
            continue;
        }
        if !f.is_keyword(i, b"use") || is_group_use(f, i) || !is_import(f, i) {
            continue;
        }
        anchor = f.find_last(anchor..i, is_anchor).unwrap_or(anchor);
        let import = import_at(f, i);
        let at = groups.iter().position(|(at, _)| *at == anchor);
        let at = at.unwrap_or_else(|| {
            groups.push((anchor, Vec::new()));
            groups.len() - 1
        });
        let group = &mut groups[at].1;
        match group.iter_mut().find(|other| is_same_name(other, &import)) {
            Some(other) => *other = import,
            None => group.push(import),
        }
    }
    groups.into_iter().map(|(_, imports)| imports).collect()
}

fn is_same_name(a: &Import, b: &Import) -> bool {
    a.kind == b.kind
        && match a.kind {
            ImportKind::Const => a.name == b.name,
            _ => a.name.eq_ignore_ascii_case(&b.name),
        }
}

fn import_at(f: &PhpcsFile, at: usize) -> Import {
    let kind = match f.next_code(at).map(|next| f.orig(next)) {
        Some(b"function") => ImportKind::Function,
        Some(b"const") => ImportKind::Const,
        _ => ImportKind::Class,
    };
    let ends = |j: usize| f.is(j, b";") || f.is(j, b",");
    let end = f.find(at + 1..f.len(), ends).unwrap_or(f.len());
    let alias_at = f.find(at + 1..end, |j| f.is_keyword(j, b"as"));
    let is_name = |j: usize| j > at && f.is_name(j);
    let full_name = f
        .prev_code(alias_at.unwrap_or(end))
        .map_or(Vec::new(), |last| {
            let start = (0..last).rev().take_while(|&j| is_name(j)).last();
            f.content_of(start.unwrap_or(last)..last + 1)
        });
    let start = full_name.iter().position(|&c| c != b'\\');
    let full_name = full_name[start.unwrap_or(full_name.len())..].to_vec();
    let name = match alias_at {
        Some(alias) => f
            .find(alias + 1..f.len(), |j| f.kind(j) == Kind::Ident)
            .map_or(Vec::new(), |j| f.content(j).to_vec()),
        None => last_part(&full_name).to_vec(),
    };
    Import {
        at,
        kind,
        full_name,
        name,
    }
}

/// The "{" of "use A\{B, C}".
pub fn opens_use_group(f: &PhpcsFile, i: usize) -> bool {
    f.is(i, b"{") && f.is(f.prev_code(i), b"\\")
}

fn is_group_use(f: &PhpcsFile, at: usize) -> bool {
    f.find(at + 1..f.len(), |j| f.is(j, b";") || opens_use_group(f, j))
        .is_some_and(|j| !f.is(j, b";"))
}

/// The "use" imports a name, it belongs to no closure or class.
fn is_import(f: &PhpcsFile, at: usize) -> bool {
    let Some(next) = f.next_code(at).filter(|&next| !f.is(next, b"(")) else {
        return false;
    };
    let v = &f.orig(next);
    if v.eq_ignore_ascii_case(b"function") || v.eq_ignore_ascii_case(b"const") {
        return true;
    }
    let is_group_brace = |j: usize| {
        opens_use_group(f, j)
            || (f.is(j, b"}") && f.partner(j).is_some_and(|open| opens_use_group(f, open)))
    };
    let is_start = |j: usize| {
        f.kind(j) == Kind::OpenTag
            || f.is_any_keyword(j, &[b"declare", b"namespace"])
            || ((f.is(j, b"{") || f.is(j, b"}")) && !is_group_brace(j))
    };
    let Some(prev) = f.find_last(0..at, is_start) else {
        return true;
    };
    let is_open = f.is(prev, b"{");
    if !is_open && !f.is(prev, b"}") {
        return true;
    }
    let closer = if is_open { f.partner(prev) } else { Some(prev) };
    if closer.is_some_and(|closer| !f.closes_scope(closer)) {
        return true;
    }
    let Some(condition) = f.scope_condition(prev) else {
        return true;
    };
    if (is_open && f.is_class_like(condition)) || f.is_keyword(condition, b"use") {
        return false;
    }
    !f.is_named_function(condition) || !is_in_class(f, at)
}

fn is_in_class(f: &PhpcsFile, i: usize) -> bool {
    let mut open = f.enclosing_scope(i);
    while let Some(at) = open {
        let owner = f.brace_owner(at);
        let is_anonymous = || owner.is_some_and(|o| f.is_keyword(f.prev_code(o), b"new"));
        if owner.is_some_and(|owner| f.is_class_like(owner)) && !is_anonymous() {
            return true;
        }
        open = f.enclosing_scope(at);
    }
    false
}

/// The start of the comment that ends at i, with the comments in the lines before.
pub fn comment_start(f: &PhpcsFile, i: usize) -> usize {
    if f.kind(i) == Kind::DocComment {
        return f.doc_opener(i);
    }
    let mut start = i;
    while let Some(prev) = f.find_last(0..start, |j| f.kind(j) == Kind::Comment)
        && f.line(prev) + 1 == f.line(start)
    {
        start = prev;
    }
    start
}
