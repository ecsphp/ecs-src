use std::cmp::Ordering;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_uses::{Import, ImportKind, comment_start, imports, last_part, opens_use_group};
use crate::stream::Stream;

/// Sorts the imports of each namespace: classes, functions, constants. With
/// not_psr12 constants come before functions, with case_sensitive upper case
/// before lower case.
#[derive(Clone, Copy, Default)]
pub struct AlphabeticallySortedUses {
    pub not_psr12: bool,
    pub case_sensitive: bool,
}

impl Fixer for AlphabeticallySortedUses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/AlphabeticallySortedUsesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// OrderedImports sorts "A\B" and "A_B" the other way round.
    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        if let Some(v) = options.get("psr12Compatible").and_then(Value::as_bool) {
            rule.not_psr12 = !v;
        }
        if let Some(v) = options.get("caseSensitive").and_then(Value::as_bool) {
            rule.case_sensitive = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let uses = (0..s.len()).filter(|&i| s.is_keyword(Some(i), b"use"));
        uses.take(2).count() == 2 && fix_file(s, |f| self.sort_first_unsorted(f))
    }
}

impl AlphabeticallySortedUses {
    fn sort_first_unsorted(&self, f: &PhpcsFixer) {
        let compare = |a: &Import, b: &Import| self.compare(a, b);
        if f.find(0..f.len(), |i| opens_use_group(f, i)).is_some() {
            return;
        }
        let is_unsorted = |group: &Vec<Import>| !group.is_sorted_by(|a, b| compare(a, b).is_le());
        let Some(group) = imports(f).into_iter().find(is_unsorted) else {
            return;
        };
        let end_of = |import: &Import| {
            f.find(import.at..f.len(), |i| f.is(i, b";") || f.is(i, b","))
                .filter(|&end| f.is(end, b";"))
        };
        // "use A, B;"
        if group.iter().any(|import| end_of(import).is_none()) {
            return;
        }
        let Some(end) = group.last().and_then(end_of) else {
            return;
        };
        let mut start = group[0].at;
        let mut lines: Vec<(&Import, Vec<u8>)> = Vec::new();
        for import in &group {
            let mut line = Vec::new();
            if let Some(before) = f.prev_non_space(import.at).filter(|&i| f.is_comment(i))
                && !f
                    .content_of(before..import.at)
                    .ends_with(&[f.eol, f.eol].concat())
            {
                let comment = comment_start(f, before);
                line = f.content_of(comment..before + 1);
                if !line.ends_with(f.eol) {
                    line.extend_from_slice(f.eol);
                }
                if start == import.at {
                    start = comment;
                }
            }
            line.extend_from_slice(match import.kind {
                ImportKind::Class => b"use ",
                ImportKind::Function => b"use function ",
                ImportKind::Const => b"use const ",
            });
            line.extend_from_slice(&import.full_name);
            if last_part(&import.full_name) != import.name {
                line.extend_from_slice(b" as ");
                line.extend_from_slice(&import.name);
            }
            line.push(b';');
            lines.push((import, line));
        }
        lines.sort_by(|(a, _), (b, _)| compare(a, b));
        let lines: Vec<Vec<u8>> = lines.into_iter().map(|(_, line)| line).collect();
        let lines = lines.join(f.eol);
        f.changeset(|| f.change_range(start..end + 1, &lines));
    }

    fn compare(&self, a: &Import, b: &Import) -> Ordering {
        let parts = |import: &Import| -> Vec<Vec<u8>> {
            let name = match self.case_sensitive {
                true => import.full_name.clone(),
                false => import.full_name.to_ascii_lowercase(),
            };
            name.split(|&c| c == b'\\').map(<[u8]>::to_vec).collect()
        };
        let order = |kind: ImportKind| match (kind, self.not_psr12) {
            (ImportKind::Class, _) => 1,
            (ImportKind::Function, false) | (ImportKind::Const, true) => 2,
            (ImportKind::Function, true) | (ImportKind::Const, false) => 3,
        };
        order(a.kind)
            .cmp(&order(b.kind))
            .then_with(|| parts(a).cmp(&parts(b)))
    }
}
