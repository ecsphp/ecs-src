use std::cmp::Ordering;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_uses::{Import, ImportKind, comment_start, imports, last_part, opens_use_group};
use crate::stream::Stream;

/// Sorts the imports of each namespace: classes, functions, constants.
pub struct AlphabeticallySortedUses;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let uses = (0..s.len()).filter(|&i| s.is_keyword(Some(i), b"use"));
        uses.take(2).count() == 2 && fix_file(s, sort_first_unsorted)
    }
}

fn sort_first_unsorted(f: &PhpcsFixer) {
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

fn compare(a: &Import, b: &Import) -> Ordering {
    let parts = |import: &Import| -> Vec<Vec<u8>> {
        let name = import.full_name.to_ascii_lowercase();
        name.split(|&c| c == b'\\').map(<[u8]>::to_vec).collect()
    };
    a.kind.cmp(&b.kind).then_with(|| parts(a).cmp(&parts(b)))
}
