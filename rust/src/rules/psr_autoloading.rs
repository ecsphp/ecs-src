use std::path::{Component, Path};

use crate::fixer::{Fixer, SOURCE_BASE};
use crate::lexer::lex;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Renames the class of a file to the name of the file.
pub struct PsrAutoloading;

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
        let Some((class, namespace)) = only_class(s) else {
            return false;
        };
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

/// The name of the only class of the file, and its namespace.
fn only_class(s: &Stream) -> Option<(usize, Vec<u8>)> {
    let mut namespace = None;
    let mut class = None;
    for i in 0..s.len() {
        if s.is_keyword(Some(i), b"namespace") {
            let start = s.next_meaningful(i)?;
            let end = (start..s.len()).find(|&j| s.is_any_punct(Some(j), &[b";", b"{"]))?;
            let name: Vec<u8> = (start..end).flat_map(|j| s.at(j).value.to_vec()).collect();
            if namespace.replace(name.trim_ascii().to_vec()).is_some() {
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
    Some((class?, namespace.unwrap_or_default()))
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
