use crate::array_items::ensure_whitespace;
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
        for uses in namespace_imports(s).iter().rev() {
            for pair in uses.windows(2).rev() {
                if pair[0].kind != pair[1].kind {
                    changed |= ensure_blank_line(s, pair[0].end + 1);
                }
            }
        }
        changed
    }
}

fn ensure_blank_line(s: &mut Stream, from: usize) -> bool {
    let last = s.len() - 1;
    let i = (from..last)
        .find_map(|i| match s.kind(i) {
            Kind::Whitespace | Kind::Comment | Kind::DocComment => {
                s.at(i).has_newline().then_some(i)
            }
            _ => Some(i - 1),
        })
        .unwrap_or(last);
    let line_break = [b"\n\n", s.detect_indent(i).as_slice()].concat();
    ensure_whitespace(s, i, 1, &line_break)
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

/// An import statement, from its "use" to the ";" or "?>".
#[derive(Clone, Copy)]
pub(super) struct Import {
    pub start: usize,
    pub end: usize,
    pub kind: ImportKind,
}

/// TokensAnalyzer::getImportUseIndexes: the imports of each namespace, also of
/// groups.
pub(super) fn namespace_imports(s: &Stream) -> Vec<Vec<Import>> {
    let mut namespaces = vec![Vec::new()];
    // class-like bodies hold no import
    let mut i = 0;
    while i < s.len() {
        if s.is_keyword(Some(i), b"namespace") && !s.is_punct(s.next_non_whitespace(i), b"\\") {
            namespaces.push(Vec::new());
        } else if s.is_class_like(i)
            && let Some(close) = class_body(s, i).and_then(|open| s.match_forward(open))
        {
            i = close;
        } else if s.is_keyword(Some(i), b"use") && !s.is_punct(s.next_meaningful(i), b"(") {
            let first = s.next_meaningful(i);
            let kind = if s.is_keyword(first, b"function") {
                ImportKind::Function
            } else if s.is_keyword(first, b"const") {
                ImportKind::Const
            } else {
                ImportKind::Class
            };
            let end = (i + 1..s.len())
                .find(|&j| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag);
            if let Some(end) = end
                && let Some(uses) = namespaces.last_mut()
            {
                uses.push(Import {
                    start: i,
                    end,
                    kind,
                });
                i = end;
            }
        }
        i += 1;
    }
    namespaces
}

/// The "{" of the class at i, after its constructor arguments.
fn class_body(s: &Stream, i: usize) -> Option<usize> {
    let mut brace = s.next_punct(i, &[b"(", b"{"])?;
    if s.is_punct(Some(brace), b"(") {
        brace = s.next_punct(s.match_forward(brace)?, &[b"{"])?;
    }
    Some(brace)
}
