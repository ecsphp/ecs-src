use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Drops an alias equal to the imported name: "use A\B as B;" -> "use A\B  ;".
/// Like PHP-CS-Fixer it leaves the whitespace around the alias.
pub struct NoUnneededImportAlias;

impl Fixer for NoUnneededImportAlias {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\NoUnneededImportAliasFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/NoUnneededImportAliasFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            // removals below only shift tokens at or after i - 1
            if i >= s.len() || !s.is_keyword(Some(i), b"as") {
                continue;
            }
            if let Some(alias) = unneeded_alias(s, i) {
                remove_and_merge_space(s, alias);
                remove_and_merge_space(s, i);
                changed = true;
            }
        }
        changed
    }
}

fn unneeded_alias(s: &Stream, i: usize) -> Option<usize> {
    let alias = s.next_meaningful(i).filter(|&n| s.kind(n) == Kind::Ident)?;
    let name = s.prev_meaningful(i).filter(|&p| s.kind(p) == Kind::Ident)?;
    if s.at(name).value != s.at(alias).value {
        return None;
    }
    let mut j = s.prev_meaningful(name)?;
    while s.kind(j) == Kind::Ident
        || s.is_keyword(Some(j), b"as")
        || s.is_punct(Some(j), b"\\")
        || s.is_punct(Some(j), b",")
    {
        j = s.prev_meaningful(j)?;
    }
    if s.is_keyword(Some(j), b"function") || s.is_keyword(Some(j), b"const") {
        j = s.prev_meaningful(j)?;
    }
    // the "{" of "use App\{Foo, Bar}", not of a trait adaptation
    let in_group = s.is_punct(Some(j), b"{") && s.is_punct(s.prev_meaningful(j), b"\\");
    (s.is_keyword(Some(j), b"use") || in_group).then_some(alias)
}

/// Tokens::clearTokenAndMergeSurroundingWhitespace
fn remove_and_merge_space(s: &mut Stream, i: usize) {
    s.remove_at(i);
    if i > 0 && i < s.len() && s.kind(i - 1) == Kind::Whitespace && s.kind(i) == Kind::Whitespace {
        let merged = [s.at(i - 1).value.as_slice(), &s.at(i).value].concat();
        s.set_value(i - 1, merged);
        s.remove_at(i);
    }
}
