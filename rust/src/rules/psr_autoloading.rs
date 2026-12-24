use std::path::{Component, Path};

use crate::calls::{ident, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Renames the class of a file to the name of the file. With dir, only under
/// that directory: the class gets the directories below it as a prefix, and the
/// namespace their casing.
#[derive(Clone, Default)]
pub struct PsrAutoloading {
    pub dir: String,
}

impl Fixer for PsrAutoloading {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\PsrAutoloadingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/PsrAutoloadingFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    /// Nothing changes the name where other files use the class.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(dir) = options.get("dir").and_then(Value::as_str) {
            f.dir = dir.to_string();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let path = s
            .path
            .as_ref()
            .and_then(|path| std::path::absolute(path).ok());
        let Some(path) = path else {
            return false;
        };
        let Some(file_name) = class_name_of(&path) else {
            return false;
        };
        if !self.dir.is_empty() {
            return fix_under(s, &path, &file_name, Path::new(&self.dir));
        }
        let Some((class, namespace)) = only_class(s, &[b";", b"{"]) else {
            return false;
        };
        let namespace = namespace.map(|n| n.2).unwrap_or_default();
        let name = expected_name(&path, &file_name, &namespace, &s.at(class).value);
        if s.at(class).value == name {
            return false;
        }
        s.set_value(class, name);
        true
    }
}

/// The name that the class in the file should have, if any.
fn class_name_of(path: &Path) -> Option<Vec<u8>> {
    if !path.extension()?.eq_ignore_ascii_case("php") {
        return None;
    }
    let is_fixture = |part: Component| {
        let part = part.as_os_str().to_string_lossy().to_lowercase();
        matches!(part.as_str(), "stub" | "stubs" | "fixture" | "fixtures")
    };
    if path.parent()?.components().any(is_fixture) {
        return None;
    }
    let name = path.file_stem()?.as_encoded_bytes().to_vec();
    let is_word = |t: &Token| t.kind == Kind::Ident && t.value == name;
    let tokens = lex(&[b"<?php class ", name.as_slice(), b" {}"].concat());
    (tokens.iter().any(is_word) && !name.starts_with(b"__")).then_some(name)
}

/// The absolute path without "." and "..", its parts joined by "/".
fn clean(path: &Path) -> Option<Vec<u8>> {
    let mut parts: Vec<&[u8]> = Vec::new();
    let path = std::path::absolute(path).ok()?;
    for part in path.components() {
        match part {
            Component::Normal(part) => parts.push(part.as_encoded_bytes()),
            Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    Some([b"/", parts.join(&b'/').as_slice()].concat())
}

/// The fix for a file under the configured directory.
fn fix_under(s: &mut Stream, path: &Path, file_name: &[u8], dir: &Path) -> bool {
    let (Some(path), Some(root)) = (clean(path), clean(dir)) else {
        return false;
    };
    if !path.starts_with(&root) {
        return false;
    }
    let Some((class, namespace)) = only_class(s, &[b";"]) else {
        return false;
    };
    let last_slash = path.iter().rposition(|&c| c == b'/').unwrap_or(0);
    let file_dir = &path[..last_slash.max(1)];
    let below = file_dir.strip_prefix(root.as_slice()).unwrap_or(file_dir);
    let below: Vec<u8> = below
        .iter()
        .map(|&c| if c == b'/' { b'\\' } else { c })
        .collect();
    let below = trim_backslashes(&below);

    // the directories that the namespace does not name
    let mut location: Vec<&[u8]> = below.rsplit(|&c| c == b'\\').collect();
    if let Some((_, _, namespace)) = &namespace {
        for (k, part) in namespace.rsplit(|&c| c == b'\\').enumerate() {
            if k >= location.len() || !part.eq_ignore_ascii_case(location[k]) {
                break;
            }
            location[k] = b"";
        }
    }
    let mut name = Vec::new();
    for part in location.iter().rev().filter(|part| !part.is_empty()) {
        name.extend_from_slice(part);
        name.push(b'_');
    }
    name.extend_from_slice(file_name);

    let mut changed = false;
    if s.at(class).value != name {
        s.set_value(class, name);
        changed = true;
    }
    let Some((start, end, namespace)) = namespace else {
        return changed;
    };
    if root.len() >= file_dir.len() {
        return changed;
    }
    let expected: Vec<u8> = file_dir[root.len() + 1..]
        .iter()
        .map(|&c| if c == b'/' { b'\\' } else { c })
        .collect();
    let Some(kept) = namespace.len().checked_sub(expected.len()) else {
        return changed;
    };
    let written = &namespace[kept..];
    if written == expected.as_slice() || !written.eq_ignore_ascii_case(&expected) {
        return changed;
    }
    let corrected = [&namespace[..kept], expected.as_slice()].concat();
    let mut tokens = Vec::new();
    for (i, part) in corrected.split(|&c| c == b'\\').enumerate() {
        if i > 0 {
            tokens.push(punct(b"\\"));
        }
        tokens.push(ident(part));
    }
    s.replace_range(start, end - 1, tokens);
    true
}

fn trim_backslashes(v: &[u8]) -> &[u8] {
    let start = v.iter().position(|&c| c != b'\\').unwrap_or(v.len());
    let end = v.iter().rposition(|&c| c != b'\\').map_or(start, |i| i + 1);
    &v[start..end]
}

/// The name of the only class of the file, and its namespace: where its name
/// starts, what ends it, and the name.
#[allow(clippy::type_complexity)]
fn only_class(
    s: &Stream,
    namespace_ends: &[&[u8]],
) -> Option<(usize, Option<(usize, usize, Vec<u8>)>)> {
    let mut namespace = None;
    let mut class = None;
    for i in 0..s.len() {
        if s.is_keyword(Some(i), b"namespace") {
            let start = s.next_meaningful(i)?;
            let end = (start..s.len()).find(|&j| s.is_any_punct(Some(j), namespace_ends))?;
            let name: Vec<u8> = (start..end).flat_map(|j| s.at(j).value.to_vec()).collect();
            let name = name.trim_ascii().to_vec();
            if namespace.replace((start, end, name)).is_some() {
                return None;
            }
        } else if s.is_any_keyword(Some(i), &[b"class", b"interface", b"trait", b"enum"]) {
            let prev = s.prev_meaningful(i);
            if s.is_keyword(Some(i), b"class")
                && (s.is_keyword(prev, b"new") || s.is_punct(prev, b"::"))
            {
                continue;
            }
            if class.replace(s.next_meaningful(i)?).is_some() {
                return None;
            }
        }
    }
    Some((class?, namespace))
}

/// The name of the file, behind the directories that are part of the old name:
/// "Foo_Bar" in "Foo/Bar.php".
fn expected_name(path: &Path, file_name: &[u8], namespace: &[u8], old: &[u8]) -> Vec<u8> {
    let directories = path.parent().into_iter().flat_map(Path::components);
    let directories: Vec<&[u8]> = directories
        .filter(|part| matches!(part, Component::Normal(_)))
        .map(|part| part.as_os_str().as_encoded_bytes())
        .collect();
    let in_namespace = directories
        .iter()
        .rev()
        .zip(namespace.rsplit(|&c| c == b'\\'))
        .take_while(|(directory, part)| directory.eq_ignore_ascii_case(part))
        .count();
    let mut name = file_name.to_vec();
    for directory in directories.iter().rev().skip(in_namespace) {
        let longer = [directory, &b"_"[..], &name].concat();
        let end = old.len().checked_sub(longer.len()).map(|from| &old[from..]);
        if !end.is_some_and(|end| end.eq_ignore_ascii_case(&longer)) {
            break;
        }
        name = longer;
    }
    name
}
