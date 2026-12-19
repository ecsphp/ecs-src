use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes the leading backslash of an import: "use \\Foo;" -> "use Foo;".
pub struct NoLeadingImportSlash;

impl Fixer for NoLeadingImportSlash {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\NoLeadingImportSlashFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/NoLeadingImportSlashFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_import_slashes(s)
    }
}

pub(super) fn remove_import_slashes(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        // a trait use keeps its backslash
        if s.is_keyword(Some(i), b"use") && !s.in_class_like_body(i) {
            let mut next = s.next_non_whitespace(i);
            if let Some(n) = next
                && (s.is_keyword(next, b"function") || s.is_keyword(next, b"const"))
            {
                next = s.next_non_whitespace(n);
            }
            if let Some(n) = next
                && s.is_punct(next, b"\\")
            {
                s.remove_at(n);
                changed = true;
            }
        }
        i += 1;
    }
    changed
}
