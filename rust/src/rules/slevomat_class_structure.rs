use std::collections::HashMap;

use super::slevomat_type_hints_shared::attribute_names;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{content, function_paren, is_property};
use crate::phpcs_scope::{LevelMap, PhpcsScopes};
use crate::phpdoc_parser::{TypeKind, tags};
use crate::slevomat_phpdoc::{Docs, doc_open_before};
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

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

    /// "groups" and "methodGroups": an order that Slevomat refuses sorts nothing.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        with_options(ClassStructure, Order::from_config(options), |order, s| {
            order.as_ref().is_some_and(|order| fix_with(order, s))
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&Order::default(), s)
    }
}

fn fix_with(order: &Order, s: &mut Stream) -> bool {
    fix_file(s, |f| {
        if !(0..f.len()).any(|i| f.is_class_like(i)) {
            return;
        }
        let members = Members {
            f,
            map: PhpcsScopes::level_map(f),
            order,
            docs: Docs::new(f),
        };
        for i in 0..f.len() {
            if matches!(
                f.scopes().codes[i],
                "class" | "interface" | "trait" | "enum"
            ) {
                members.sort(f, i);
            }
        }
    })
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
    /// Sorted with the magic methods unless the order names it.
    InvokeMethod,
}

/// The groups that an order has to hold, by name.
const SUPPORTED: &[&str] = &[
    "uses",
    "enum cases",
    "public constants",
    "protected constants",
    "private constants",
    "public properties",
    "public static properties",
    "protected properties",
    "protected static properties",
    "private properties",
    "private static properties",
    "public static final methods",
    "public static abstract methods",
    "protected static final methods",
    "protected static abstract methods",
    "public final methods",
    "public abstract methods",
    "protected final methods",
    "protected abstract methods",
    "constructor",
    "static constructors",
    "destructor",
    "public methods",
    "public static methods",
    "protected methods",
    "protected static methods",
    "private methods",
    "private static methods",
    "magic methods",
];

const INVOKE_METHOD: &str = "invoke method";

const FINAL_METHODS: &str = "final methods";

/// The groups and shortcuts that a shortcut stands for.
fn shortcut(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "constants" => &[
            "public constants",
            "protected constants",
            "private constants",
        ],
        "static properties" => &[
            "public static properties",
            "protected static properties",
            "private static properties",
        ],
        "properties" => &[
            "static properties",
            "public properties",
            "protected properties",
            "private properties",
        ],
        "all public methods" => &[
            "public final methods",
            "public static final methods",
            "public abstract methods",
            "public static abstract methods",
            "public static methods",
            "public methods",
        ],
        "all protected methods" => &[
            "protected final methods",
            "protected static final methods",
            "protected abstract methods",
            "protected static abstract methods",
            "protected static methods",
            "protected methods",
        ],
        "all private methods" => &["private static methods", "private methods"],
        FINAL_METHODS => &[
            "public final methods",
            "protected final methods",
            "public static final methods",
            "protected static final methods",
        ],
        "abstract methods" => &[
            "public abstract methods",
            "protected abstract methods",
            "public static abstract methods",
            "protected static abstract methods",
        ],
        "static methods" => &[
            "static constructors",
            "public static final methods",
            "protected static final methods",
            "public static abstract methods",
            "protected static abstract methods",
            "public static methods",
            "protected static methods",
            "private static methods",
        ],
        "methods" => &[
            FINAL_METHODS,
            "abstract methods",
            "static methods",
            "constructor",
            "destructor",
            "public methods",
            "protected methods",
            "private methods",
            "magic methods",
        ],
        _ => return None,
    })
}

fn unpack_shortcut(name: &str) -> Vec<&'static str> {
    let mut groups = Vec::new();
    for &item in shortcut(name).unwrap_or_default() {
        if SUPPORTED.contains(&item) {
            groups.push(item);
        } else {
            groups.extend(unpack_shortcut(item));
        }
    }
    groups
}

/// The parts of a list with commas, trimmed, without the empty ones.
fn split_list(v: &str) -> impl Iterator<Item = &str> {
    v.split(',').map(str::trim).filter(|part| !part.is_empty())
}

/// What a method has to have to be in a group of "methodGroups".
struct Requirement {
    /// In lower case, with a "*" at one end for any text there.
    name: Option<String>,
    /// In lower case.
    attributes: Vec<String>,
    annotations: Vec<String>,
}

struct MethodGroup {
    /// The group among those of the order.
    id: usize,
    requirements: Vec<Requirement>,
}

/// The place of each group: a group is the index of its name, the supported
/// ones come first, in the order of Group.
struct Order {
    /// None for a group that the order does not hold.
    ranks: Vec<Option<usize>>,
    method_groups: Vec<MethodGroup>,
}

impl Default for Order {
    fn default() -> Self {
        let mut ranks: Vec<Option<usize>> = (0..SUPPORTED.len()).map(Some).collect();
        ranks.push(None);
        Order {
            ranks,
            method_groups: Vec::new(),
        }
    }
}

impl Order {
    /// None where Slevomat throws: an unknown group or a missing one.
    fn from_config(options: &Value) -> Option<Self> {
        let groups: Vec<&str> = match options.get("groups").and_then(Value::as_array) {
            Some(items) => items.iter().filter_map(Value::as_str).collect(),
            None => Vec::new(),
        };
        let method_groups = method_groups(options.get("methodGroups"));
        let mut names: Vec<String> = SUPPORTED.iter().map(|name| name.to_string()).collect();
        names.push(INVOKE_METHOD.to_string());
        let mut by_id = Vec::new();
        for (name, requirements) in method_groups {
            let known = names.iter().position(|known| *known == name);
            let id = known.unwrap_or(names.len());
            if known.is_none() {
                names.push(name);
            }
            by_id.push(MethodGroup { id, requirements });
        }
        let is_method_group = |name: &str| {
            let id = names.iter().position(|known| known == name);
            by_id.iter().any(|group| Some(group.id) == id)
        };
        let is_group = |name: &str| {
            SUPPORTED.contains(&name) || name == INVOKE_METHOD || is_method_group(name)
        };

        let mut keys: Vec<String> = Vec::new();
        let mut with_shortcuts: HashMap<String, usize> = HashMap::new();
        let lines = groups.iter().map(|line| line.trim());
        for (n, line) in lines.filter(|line| !line.is_empty()).enumerate() {
            for name in split_list(&line.to_lowercase()) {
                let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                if !is_group(&name) && shortcut(&name).is_none() {
                    return None;
                }
                if !with_shortcuts.contains_key(&name) {
                    keys.push(name.clone());
                }
                with_shortcuts.insert(name, n + 1);
            }
        }
        let mut normalized: HashMap<&str, usize> = HashMap::new();
        for name in &keys {
            let rank = with_shortcuts[name];
            if is_group(name) {
                normalized.insert(name, rank);
                continue;
            }
            for unpacked in unpack_shortcut(name) {
                if !with_shortcuts.contains_key(unpacked) {
                    normalized.entry(unpacked).or_insert(rank);
                }
            }
        }
        if normalized.is_empty() && by_id.is_empty() {
            return Some(Order::default());
        }
        let ranks: Vec<Option<usize>> = names
            .iter()
            .map(|name| normalized.get(name.as_str()).copied())
            .collect();
        let is_missing = |id: usize| ranks[id].is_none();
        if (0..SUPPORTED.len()).any(is_missing) || by_id.iter().any(|group| is_missing(group.id)) {
            return None;
        }
        Some(Order {
            ranks,
            method_groups: by_id,
        })
    }

    fn rank(&self, group: usize) -> usize {
        self.ranks.get(group).copied().flatten().unwrap_or(0)
    }
}

/// The groups of "methodGroups" in lower case with what their methods need,
/// in the order of the config.
fn method_groups(config: Option<&Value>) -> Vec<(String, Vec<Requirement>)> {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut add = |key: &str, value: &Value| {
        let value = match value {
            Value::String(v) => v.trim().to_string(),
            Value::Number(n) => n.clone(),
            _ => return,
        };
        let key = key.trim();
        if key.is_empty() || value.is_empty() {
            return;
        }
        match entries.iter_mut().find(|entry| entry.0 == key) {
            Some(entry) => entry.1 = value,
            None => entries.push((key.to_string(), value)),
        }
    };
    match config {
        Some(Value::Object(fields)) => fields.iter().for_each(|(key, value)| add(key, value)),
        Some(Value::Array(items)) => {
            for (i, value) in items.iter().enumerate() {
                add(&i.to_string(), value);
            }
        }
        _ => {}
    }

    let mut out: Vec<(String, Vec<Requirement>)> = Vec::new();
    for (key, value) in entries {
        let name = key.to_lowercase();
        let requirements = split_list(&value).map(requirement).collect();
        match out.iter_mut().find(|group| group.0 == name) {
            Some(group) => group.1 = requirements,
            None => out.push((name, requirements)),
        }
    }
    out
}

/// "name#Attribute@annotation": each part after the name starts at its mark.
fn requirement(definition: &str) -> Requirement {
    let marks = definition.match_indices(['#', '@']).map(|(at, _)| at);
    let mut bounds: Vec<usize> = marks.collect();
    bounds.push(definition.len());
    let mut requirement = Requirement {
        name: Some(definition[..bounds[0]].to_lowercase()).filter(|name| !name.is_empty()),
        attributes: Vec::new(),
        annotations: Vec::new(),
    };
    for part in bounds.windows(2) {
        let text = &definition[part[0] + 1..part[1]];
        if definition[part[0]..].starts_with('#') {
            requirement.attributes.push(text.to_lowercase());
        } else {
            requirement.annotations.push(text.to_string());
        }
    }
    requirement
}

/// Members of one group in a row.
struct Run {
    group: usize,
    first: usize,
    last: usize,
}

struct Members<'a> {
    f: &'a PhpcsFile,
    map: LevelMap,
    order: &'a Order,
    docs: Docs<'a>,
}

impl Members<'_> {
    /// Moves the first run of members that comes too late.
    fn sort(&self, f: &PhpcsFixer, class: usize) {
        let order = self.order;
        let scope = f.scopes().scopes[class];
        let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
            return;
        };
        let mut after = open;
        // the first member of the last run of each group
        let mut firsts: Vec<(usize, usize)> = Vec::new();
        let mut expected = 0;
        while let Some(mut run) = self.next_run(after, close, self.map.levels[class] + 1) {
            after = run.last;
            if run.group == Group::InvokeMethod as usize && order.ranks[run.group].is_none() {
                run.group = Group::MagicMethods as usize;
            }
            let rank = order.rank(run.group);
            if rank >= expected {
                match firsts.iter_mut().find(|first| first.0 == run.group) {
                    Some(first) => first.1 = run.first,
                    None => firsts.push((run.group, run.first)),
                }
                expected = rank;
            } else if let Some(next) = firsts.iter().find(|first| order.rank(first.0) > rank) {
                move_before(f, &run, next.1);
                return;
            }
        }
    }

    fn next_run(&self, after: usize, close: usize, level: isize) -> Option<Run> {
        let f = self.f;
        let mut run: Option<Run> = None;
        let mut i = after;
        while i + 1 < close {
            i += 1;
            if !is_member(f, i) || self.map.levels[i] != level {
                continue;
            }
            let group = self.group_of(i);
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

    fn group_of(&self, i: usize) -> usize {
        let f = self.f;
        if f.scopes().codes[i] == "function" {
            let name = method_name(f, i);
            if special_method(&name).is_none()
                && let Some(group) = self.method_group(i, &name)
            {
                return group;
            }
        }
        group_of(f, i) as usize
    }

    /// The group of "methodGroups" that the method belongs to.
    fn method_group(&self, function: usize, name: &[u8]) -> Option<usize> {
        for group in &self.order.method_groups {
            for requirement in &group.requirements {
                if let Some(required) = &requirement.name {
                    let required = required.as_bytes();
                    let is_named = if let Some(prefix) = required.strip_suffix(b"*") {
                        name != prefix && name.starts_with(prefix)
                    } else if let Some(suffix) = required.strip_prefix(b"*") {
                        name != suffix && name.ends_with(suffix)
                    } else {
                        name == required
                    };
                    if !is_named {
                        continue;
                    }
                }
                if self.has_annotations(function, &requirement.annotations)
                    && self.has_attributes(function, &requirement.attributes)
                {
                    return Some(group.id);
                }
            }
        }
        None
    }

    fn has_annotations(&self, function: usize, required: &[String]) -> bool {
        if required.is_empty() {
            return true;
        }
        let open = doc_open_before(self.f, function);
        let annotations = open.map_or_else(Vec::new, |open| self.docs.annotations(open, ""));
        let has = |name: &String| annotations.iter().any(|a| a.name[..] == format!("@{name}"));
        required.iter().all(has)
    }

    fn has_attributes(&self, function: usize, required: &[String]) -> bool {
        if required.is_empty() {
            return true;
        }
        let names = self.attributes(function);
        required.iter().all(|name| names.contains(name))
    }

    /// The names of the attributes in the first group of the member, in full
    /// and in lower case.
    fn attributes(&self, member: usize) -> Vec<String> {
        let f = self.f;
        let mut opener = None;
        let mut from = member;
        while let Some(end) = f
            .prev(from, |j| {
                f.kind(j) == Kind::AttributeEnd || is_boundary(f, j)
            })
            .filter(|&j| f.kind(j) == Kind::AttributeEnd)
            && let Some(open) = f.partner(end)
        {
            opener = Some(open);
            from = open + 1;
        }
        let Some(opener) = opener else {
            return Vec::new();
        };
        let imports = self.docs.imports();
        let full_name = |name: &Vec<u8>| {
            let name = imports.resolve_class_name(opener, name);
            let name = String::from_utf8_lossy(&name).to_lowercase();
            name.trim_start_matches('\\').to_string()
        };
        attribute_names(f, opener).iter().map(full_name).collect()
    }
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

/// The name of the method in lower case.
fn method_name(f: &PhpcsFile, function: usize) -> Vec<u8> {
    let open = function_paren(f, function).unwrap_or(function);
    let is_word = |&j: &usize| matches!(f.kind(j), Kind::Ident | Kind::Keyword);
    let name = (function + 1..open).find(is_word);
    name.map_or_else(Vec::new, |j| f.orig(j).to_ascii_lowercase())
}

/// The group of a method that PHP calls on its own.
fn special_method(name: &[u8]) -> Option<Group> {
    match name {
        b"__construct" => Some(Group::Constructor),
        b"__destruct" => Some(Group::Destructor),
        b"__invoke" => Some(Group::InvokeMethod),
        b"__call" | b"__callstatic" | b"__get" | b"__set" | b"__isset" | b"__unset"
        | b"__sleep" | b"__wakeup" | b"__serialize" | b"__unserialize" | b"__tostring"
        | b"__set_state" | b"__clone" | b"__debuginfo" => Some(Group::MagicMethods),
        _ => None,
    }
}

fn method_group(f: &PhpcsFile, i: usize, visibility: Visibility, is_static: bool) -> Group {
    use Visibility::{Private, Protected, Public};
    if let Some(group) = special_method(&method_name(f, i)) {
        return group;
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
