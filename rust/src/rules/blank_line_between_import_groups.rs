use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts a blank line between class, function and const imports.
pub struct BlankLineBetweenImportGroups;

impl Fixer for BlankLineBetweenImportGroups {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\BlankLineBetweenImportGroupsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/BlankLineBetweenImportGroupsFixer.php")
    }

    fn priority(&self) -> i32 {
        -40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            let Some((mut semicolon, mut kind)) = import(s, i) else {
                i += 1;
                continue;
            };
            while let Some(next) = s.next_non_whitespace(semicolon)
                && let Some((next_semicolon, next_kind)) = import(s, next)
            {
                let space = s.at(next - 1);
                if kind != next_kind
                    && space.kind == Kind::Whitespace
                    && space.has_newline()
                    && space.value != b"\n\n"
                {
                    s.set_value(next - 1, b"\n\n");
                    changed = true;
                }
                (semicolon, kind) = (next_semicolon, next_kind);
            }
            i = semicolon + 1;
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ImportKind {
    Class,
    Function,
    Const,
}

/// The ";" and kind of the import at i; None for a group, closure or trait use.
pub(super) fn import(s: &Stream, i: usize) -> Option<(usize, ImportKind)> {
    if !s.is_keyword(Some(i), b"use") || s.in_class_like_body(i) {
        return None;
    }
    let next = s.next_non_whitespace(i);
    if s.is_punct(next, b"(") {
        return None;
    }
    let kind = if s.is_keyword(next, b"function") {
        ImportKind::Function
    } else if s.is_keyword(next, b"const") {
        ImportKind::Const
    } else {
        ImportKind::Class
    };
    (i + 1..s.len())
        .find(|&j| s.is_punct(Some(j), b"{") || s.is_punct(Some(j), b";"))
        .filter(|&j| s.is_punct(Some(j), b";"))
        .map(|semicolon| (semicolon, kind))
}
