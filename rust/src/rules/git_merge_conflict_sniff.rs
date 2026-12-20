use crate::phpcs_file::{DocPart, PhpcsFile, ltrim, trim};
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::token::Kind;

/// Reports the "<<<<<<<", "=======" and ">>>>>>>" lines of an unsolved merge.
pub struct GitMergeConflictSniff;

impl ReportOnly for GitMergeConflictSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\VersionControl\GitMergeConflictSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        if f.next(0, |i| f.kind(i) == Kind::OpenTag).is_none() {
            return;
        }
        for i in (0..f.len()).filter(|&i| f.column(i) == 1) {
            if let Some((code, kind)) = boundary(f, i) {
                let message = format!("Merge conflict boundary found; type: {kind}");
                report.add(i, code, message);
            }
        }
    }
}

fn boundary(f: &PhpcsFile, i: usize) -> Option<(&'static str, &'static str)> {
    const OPENER: (&str, &str) = ("OpenerFound", "opener");
    const CLOSER: (&str, &str) = ("CloserFound", "closer");
    const DELIMITER: (&str, &str) = ("DelimiterFound", "delimiter");
    let has = |at: usize, v: &[u8]| at < f.len() && f.content(at) == v;
    // PHP takes the end of "<<<<<<< HEAD" for the start of a heredoc
    if f.is(i, b"<<") && f.is(i + 1, b"<<") {
        let is_head =
            i + 2 < f.len() && f.toks[i + 2].heredoc && trim(f.content(i + 2)) == b"<<< HEAD";
        return is_head.then_some(OPENER);
    }
    if f.is(i, b">>") && f.is(i + 1, b">>") && f.is(i + 2, b">>") {
        return (f.is(i + 3, b">") && has(i + 4, b" ")).then_some(CLOSER);
    }
    let is_doc_text = f.doc(i) == Some(DocPart::Text);
    let is_text = matches!(f.kind(i), Kind::Comment | Kind::InlineHtml)
        || is_doc_text
        || f.toks[i].heredoc && is_heredoc_text(f, i);
    let line = f.content(i);
    if !is_text {
        None
    } else if line.starts_with(b"<<<<<<< HEAD") {
        Some(OPENER)
    } else if line.starts_with(b">>>>>>> ") {
        Some(CLOSER)
    } else if is_doc_text {
        let is_line = i + 1 < f.len() && f.doc(i + 1) == Some(DocPart::Space);
        (line == b"=======" && is_line).then_some(DELIMITER)
    } else {
        (line == b"=======\n").then_some(DELIMITER)
    }
}

/// The line is neither the start nor the end of the heredoc.
fn is_heredoc_text(f: &PhpcsFile, i: usize) -> bool {
    let start = f.prev(i, |j| !f.toks[j].heredoc).map_or(0, |j| j + 1);
    if i == start {
        return false;
    }
    if f.toks.get(i + 1).is_some_and(|t| t.heredoc) {
        return true;
    }
    let label = text(f, start);
    let label = label
        .trim_start_matches("<<<")
        .trim()
        .trim_matches(['\'', '"']);
    label.is_empty() || !ltrim(f.orig(i)).starts_with(label.as_bytes())
}
