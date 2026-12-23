//! A unified diff in the shape PHP-CS-Fixer's UnifiedDiffer writes ("--- Original",
//! "+++ New", "@@ -a,b +c,d @@" hunks), as blink's diff package does.

const CONTEXT: usize = 3;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Equal,
    Del,
    Add,
}

/// The unified diff of before and after, empty when they are equal.
pub fn unified(before: &[u8], after: &[u8]) -> Vec<u8> {
    if before == after {
        return Vec::new();
    }
    let a = split_lines(before);
    let b = split_lines(after);
    let ops = diff_lines(&a, &b);

    let mut out = b"--- Original\n+++ New\n".to_vec();
    for h in hunks(&ops) {
        out.extend_from_slice(
            format!(
                "@@ -{} +{} @@\n",
                hunk_range(h.from_line, h.from_count),
                hunk_range(h.to_line, h.to_count)
            )
            .as_bytes(),
        );
        for (kind, text) in h.ops {
            out.push(match kind {
                Kind::Equal => b' ',
                Kind::Del => b'-',
                Kind::Add => b'+',
            });
            out.extend_from_slice(text);
            out.push(b'\n');
        }
    }
    out
}

/// A length of one is left out, as sebastian/diff does with collapseRanges.
fn hunk_range(start: usize, count: usize) -> String {
    if count == 1 {
        start.to_string()
    } else {
        format!("{start},{count}")
    }
}

fn split_lines(s: &[u8]) -> Vec<Vec<u8>> {
    let mut text = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'\r' && s.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        text.push(s[i]);
        i += 1;
    }
    let mut lines: Vec<Vec<u8>> = text.split(|&c| c == b'\n').map(<[u8]>::to_vec).collect();
    // a trailing newline yields a final empty line, which is not diffed
    if lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    lines
}

/// blink's LCS diff. A common prefix is taken out first: the walk below matches
/// equal lines greedily, so it would pair the same lines.
fn diff_lines<'a>(a: &'a [Vec<u8>], b: &'a [Vec<u8>]) -> Vec<(Kind, &'a [u8])> {
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let mut ops: Vec<(Kind, &[u8])> = a[..prefix]
        .iter()
        .map(|line| (Kind::Equal, line.as_slice()))
        .collect();
    let (a, b) = (&a[prefix..], &b[prefix..]);
    let (n, m) = (a.len(), b.len());
    let width = m + 1;
    let mut lcs = vec![0u32; (n + 1) * width];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i * width + j] = if a[i] == b[j] {
                lcs[(i + 1) * width + j + 1] + 1
            } else {
                lcs[(i + 1) * width + j].max(lcs[i * width + j + 1])
            };
        }
    }

    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            ops.push((Kind::Equal, &a[i]));
            i += 1;
            j += 1;
        } else if lcs[(i + 1) * width + j] >= lcs[i * width + j + 1] {
            ops.push((Kind::Del, &a[i]));
            i += 1;
        } else {
            ops.push((Kind::Add, &b[j]));
            j += 1;
        }
    }
    ops.extend(a[i..].iter().map(|line| (Kind::Del, line.as_slice())));
    ops.extend(b[j..].iter().map(|line| (Kind::Add, line.as_slice())));
    ops
}

struct Hunk<'a> {
    from_line: usize,
    from_count: usize,
    to_line: usize,
    to_count: usize,
    ops: Vec<(Kind, &'a [u8])>,
}

fn new_hunk(from_line: usize, to_line: usize, ops: Vec<(Kind, &[u8])>) -> Hunk<'_> {
    Hunk {
        from_line,
        from_count: ops.iter().filter(|(k, _)| *k != Kind::Add).count(),
        to_line,
        to_count: ops.iter().filter(|(k, _)| *k != Kind::Del).count(),
        ops,
    }
}

/// Groups the changes into hunks with up to CONTEXT equal lines around them.
fn hunks<'a>(ops: &[(Kind, &'a [u8])]) -> Vec<Hunk<'a>> {
    let mut keep = vec![false; ops.len()];
    for (i, (kind, _)) in ops.iter().enumerate() {
        if *kind == Kind::Equal {
            continue;
        }
        let hi = (i + CONTEXT).min(ops.len() - 1);
        for k in keep.iter_mut().take(hi + 1).skip(i.saturating_sub(CONTEXT)) {
            *k = true;
        }
    }

    let mut result = Vec::new();
    let mut cur = Vec::new();
    let (mut cur_from, mut cur_to) = (0, 0);
    let (mut orig_line, mut new_line) = (1, 1);
    for (i, op) in ops.iter().enumerate() {
        if keep[i] {
            if cur.is_empty() {
                (cur_from, cur_to) = (orig_line, new_line);
            }
            cur.push(*op);
        } else if !cur.is_empty() {
            result.push(new_hunk(cur_from, cur_to, std::mem::take(&mut cur)));
        }
        if op.0 != Kind::Add {
            orig_line += 1;
        }
        if op.0 != Kind::Del {
            new_line += 1;
        }
    }
    if !cur.is_empty() {
        result.push(new_hunk(cur_from, cur_to, cur));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::unified;

    #[test]
    fn equal_sources_have_no_diff() {
        assert!(unified(b"<?php\n", b"<?php\n").is_empty());
    }

    #[test]
    fn writes_hunks_with_context() {
        let before = b"<?php\na;\nb;\nc;\nd;\ne;\nf;\ng;\nh;\n";
        let after = b"<?php\na;\nb;\nc;\nD;\ne;\nf;\ng;\nh;\n";
        assert_eq!(
            String::from_utf8(unified(before, after)).unwrap(),
            "--- Original\n+++ New\n@@ -2,7 +2,7 @@\n a;\n b;\n c;\n-d;\n+D;\n e;\n f;\n g;\n"
        );
    }

    #[test]
    fn leaves_out_a_length_of_one() {
        assert_eq!(
            String::from_utf8(unified(b"a\n", b"b\n")).unwrap(),
            "--- Original\n+++ New\n@@ -1 +1 @@\n-a\n+b\n"
        );
    }
}
