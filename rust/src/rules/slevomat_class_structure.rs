use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{content, function_paren, is_property};
use crate::phpcs_scope::{LevelMap, PhpcsScopes};
use crate::phpdoc_parser::{TypeKind, tags};
use crate::stream::Stream;
use crate::token::Kind;

/// Sorts the members of a class: constants, properties, constructor, methods.
pub struct ClassStructure;

impl Fixer for ClassStructure {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ClassStructureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            if !(0..f.len()).any(|i| f.is_class_like(i)) {
                return;
            }
            let map = PhpcsScopes::level_map(f);
            for i in 0..f.len() {
                if matches!(
                    f.scopes().codes[i],
                    "class" | "interface" | "trait" | "enum"
                ) {
                    sort(f, &map, i);
                }
            }
        })
    }
}

/// In the order that they have to be in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Uses,
    EnumCases,
    PublicConstants,
    ProtectedConstants,
    PrivateConstants,
    PublicProperties,
    PublicStaticProperties,
    ProtectedProperties,
    ProtectedStaticProperties,
    PrivateProperties,
    PrivateStaticProperties,
    PublicStaticFinalMethods,
    PublicStaticAbstractMethods,
    ProtectedStaticFinalMethods,
    ProtectedStaticAbstractMethods,
    PublicFinalMethods,
    PublicAbstractMethods,
    ProtectedFinalMethods,
    ProtectedAbstractMethods,
    Constructor,
    StaticConstructors,
    Destructor,
    PublicMethods,
    PublicStaticMethods,
    ProtectedMethods,
    ProtectedStaticMethods,
    PrivateMethods,
    PrivateStaticMethods,
    MagicMethods,
}

/// Members of one group in a row.
struct Run {
    group: Group,
    first: usize,
    last: usize,
}

/// Moves the first run of members that comes too late.
fn sort(f: &PhpcsFixer, map: &LevelMap, class: usize) {
    let scope = f.scopes().scopes[class];
    let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
        return;
    };
    let mut after = open;
    let mut runs: Vec<Run> = Vec::new();
    while let Some(run) = next_run(f, map, after, close, map.levels[class] + 1) {
        after = run.last;
        if runs.last().is_none_or(|last| run.group >= last.group) {
            runs.retain(|other| other.group != run.group);
            runs.push(run);
        } else if let Some(next) = runs.iter().find(|other| other.group > run.group) {
            move_before(f, &run, next.first);
            return;
        }
    }
}

fn next_run(
    f: &PhpcsFile,
    map: &LevelMap,
    after: usize,
    close: usize,
    level: isize,
) -> Option<Run> {
    let mut run: Option<Run> = None;
    let mut i = after;
    while i + 1 < close {
        i += 1;
        if !is_member(f, i) || map.levels[i] != level {
            continue;
        }
        let group = group_of(f, i);
        match &mut run {
            Some(run) if run.group != group => break,
            Some(run) => run.last = i,
            None => {
                run = Some(Run {
                    group,
                    first: i,
                    last: i,
                });
            }
        }
        i = if f.kind(i) == Kind::Variable {
            member_end(f, i)
        } else {
            scope_end(f, i).unwrap_or(i)
        };
    }
    run
}

fn is_member(f: &PhpcsFile, i: usize) -> bool {
    match f.scopes().codes[i] {
        "use" | "enum_case" | "const" => true,
        "variable" => f.orig(i) != b"$" && is_property(f, i),
        "function" => !f.is_closure(i),
        _ => false,
    }
}

fn scope_end(f: &PhpcsFile, i: usize) -> Option<usize> {
    let scope = f.scopes().scopes[i];
    scope.closer.filter(|_| scope.condition == Some(i))
}

/// The ";" of the member, or the end of its body.
fn member_end(f: &PhpcsFile, i: usize) -> usize {
    f.next(i + 1, |j| f.is_any(j, &[b";", b"{"]))
        .and_then(|end| {
            if f.is(end, b"{") {
                f.partner(end)
            } else {
                Some(end)
            }
        })
        .unwrap_or(f.len() - 1)
}

fn is_boundary(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"{", b"}", b";"])
}

/// The keyword is in front of the member.
fn has_modifier(f: &PhpcsFile, i: usize, keyword: &[u8]) -> bool {
    let found = f.prev(i, |j| is_boundary(f, j) || f.is_keyword(j, keyword));
    f.is_keyword(found, keyword)
}

#[derive(Clone, Copy, PartialEq)]
enum Visibility {
    Public,
    Protected,
    Private,
}

fn visibility(f: &PhpcsFile, i: usize) -> Visibility {
    const PUBLIC: &[&[u8]] = &[b"public", b"public(set)"];
    let found = f.prev(i.saturating_sub(1), |j| {
        is_boundary(f, j)
            || f.is_any_keyword(j, PUBLIC)
            || f.is_any_keyword(j, &[b"protected", b"private"])
    });
    if f.is_keyword(found, b"protected") {
        Visibility::Protected
    } else if f.is_keyword(found, b"private") {
        Visibility::Private
    } else {
        Visibility::Public
    }
}

fn group_of(f: &PhpcsFile, i: usize) -> Group {
    use Visibility::{Private, Protected, Public};
    let visibility = visibility(f, i);
    let is_static = has_modifier(f, i, b"static");
    match f.scopes().codes[i] {
        "use" => Group::Uses,
        "enum_case" => Group::EnumCases,
        "const" => match visibility {
            Public => Group::PublicConstants,
            Protected => Group::ProtectedConstants,
            Private => Group::PrivateConstants,
        },
        "variable" => match (visibility, is_static) {
            (Public, false) => Group::PublicProperties,
            (Public, true) => Group::PublicStaticProperties,
            (Protected, false) => Group::ProtectedProperties,
            (Protected, true) => Group::ProtectedStaticProperties,
            (Private, false) => Group::PrivateProperties,
            (Private, true) => Group::PrivateStaticProperties,
        },
        _ => method_group(f, i, visibility, is_static),
    }
}

fn method_group(f: &PhpcsFile, i: usize, visibility: Visibility, is_static: bool) -> Group {
    use Visibility::{Private, Protected, Public};
    let open = function_paren(f, i).unwrap_or(i);
    let is_word = |&j: &usize| matches!(f.kind(j), Kind::Ident | Kind::Keyword);
    let name = (i + 1..open).find(is_word).map_or(&b""[..], |j| f.orig(j));
    match name.to_ascii_lowercase().as_slice() {
        b"__construct" => return Group::Constructor,
        b"__destruct" => return Group::Destructor,
        b"__call" | b"__callstatic" | b"__get" | b"__set" | b"__isset" | b"__unset"
        | b"__sleep" | b"__wakeup" | b"__serialize" | b"__unserialize" | b"__tostring"
        | b"__invoke" | b"__set_state" | b"__clone" | b"__debuginfo" => {
            return Group::MagicMethods;
        }
        _ => {}
    }
    if has_modifier(f, i, b"abstract") {
        return match (visibility, is_static) {
            (Public, false) => Group::PublicAbstractMethods,
            (Public, true) => Group::PublicStaticAbstractMethods,
            (_, false) => Group::ProtectedAbstractMethods,
            (_, true) => Group::ProtectedStaticAbstractMethods,
        };
    }
    if is_static && visibility == Public && is_static_constructor(f, i) {
        return Group::StaticConstructors;
    }
    match (visibility, is_static, has_modifier(f, i, b"final")) {
        (Public, false, true) => Group::PublicFinalMethods,
        (Public, true, true) => Group::PublicStaticFinalMethods,
        (Public, false, false) => Group::PublicMethods,
        (Public, true, false) => Group::PublicStaticMethods,
        (Protected, false, true) => Group::ProtectedFinalMethods,
        (Protected, true, true) => Group::ProtectedStaticFinalMethods,
        (Protected, false, false) => Group::ProtectedMethods,
        (Protected, true, false) => Group::ProtectedStaticMethods,
        (Private, false, _) => Group::PrivateMethods,
        (Private, true, _) => Group::PrivateStaticMethods,
    }
}

/// The method returns "self" or its class.
fn is_static_constructor(f: &PhpcsFile, function: usize) -> bool {
    let class = class_name_before(f, function);
    let is_class = |name: &[u8]| name == b"self" || name == class;
    if let Some(hint) = return_hint(f, function) {
        return is_class(hint.strip_prefix(b"?").unwrap_or(&hint));
    }
    let Some(open) = doc_before(f, function) else {
        return false;
    };
    let close = f.next(open, |i| f.doc(i) == Some(DocPart::Close));
    let doc = &f.src[f.start(open)..close.map_or(f.src.len(), |i| f.start(i) + f.orig(i).len())];
    let all = tags(doc).unwrap_or_default();
    let tag = all.iter().find(|tag| doc[tag.name.clone()] == *b"@return");
    tag.filter(|tag| tag.is_valid)
        .and_then(|tag| tag.doc_type.as_ref())
        .filter(|hint| hint.kind == TypeKind::Name)
        .is_some_and(|hint| hint.text == b"static" || is_class(&hint.text))
}

/// The native return type, without spaces.
fn return_hint(f: &PhpcsFile, function: usize) -> Option<Vec<u8>> {
    let close = f.closer(function_paren(f, function)?)?;
    let colon = f
        .next_effective(close + 1)
        .filter(|&colon| f.is(colon, b":"))?;
    let start = f.next_effective(colon + 1)?;
    let after = match scope_end(f, function) {
        Some(_) => f.scopes().scopes[function].opener?,
        None => f.next(start + 1, |i| f.is(i, b";"))?,
    };
    let mut hint = content(f, start, f.prev_effective(after)?);
    hint.retain(|c| !c.is_ascii_whitespace());
    Some(hint)
}

/// The name of the last class that starts before the method.
fn class_name_before(f: &PhpcsFile, i: usize) -> &[u8] {
    let Some(class) = f.prev(i, |j| f.is_class_like(j)) else {
        return b"";
    };
    let mut prev = f.prev_effective(class);
    if let Some(readonly) = prev.filter(|&j| f.is_keyword(j, b"readonly")) {
        prev = f.prev_effective(readonly);
    }
    if f.is_keyword(prev, b"new") {
        return b"class@anonymous";
    }
    let end = f.scopes().scopes[class].opener.unwrap_or(f.len());
    let is_name = |&j: &usize| f.kind(j) == Kind::Ident && !f.orig(j).contains(&b'\\');
    (class + 1..end).find(is_name).map_or(b"", |j| f.content(j))
}

/// The start of the doc comment before the member.
fn doc_before(f: &PhpcsFile, i: usize) -> Option<usize> {
    let close = f.prev(i, |j| f.doc(j) == Some(DocPart::Close) || is_boundary(f, j))?;
    f.doc(close).map(|_| f.doc_opener(close))
}

fn move_before(f: &PhpcsFixer, run: &Run, next: usize) {
    let before = f.prev(run.first, |i| is_boundary(f, i)).unwrap_or(0);
    let start = member_start(f, run.first);
    let end = match f.scopes().codes[run.last] {
        "function" | "use" => scope_end(f, run.last),
        _ => None,
    };
    let end = end.unwrap_or_else(|| member_end(f, run.last));
    let target = member_start(f, next);
    let mut moved = content(f, start, end);
    f.changeset(|| {
        (start..=end).for_each(|i| f.clear(i));
        for i in (before..start).filter(|&i| f.is_space(i)) {
            moved.extend_from_slice(f.eol);
            f.clear(i);
        }
        f.prepend(target, &crate::phpcs::spaces_to_tabs(&moved));
    });
}

/// The start of the first line of the member, with its doc comment.
fn member_start(f: &PhpcsFile, member: usize) -> usize {
    let start = doc_before(f, member.saturating_sub(1)).unwrap_or_else(|| {
        let before = f.prev(member, |i| is_boundary(f, i));
        let first = f.next_effective(before.map_or(0, |i| i + 1));
        first.unwrap_or(member)
    });
    let line = f.first_on_line(start);
    (line..=start)
        .find(|&i| !is_boundary(f, i))
        .unwrap_or(start)
}
