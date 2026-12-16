use crate::docblock::{Docblock, edit_docblocks};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;

/// Ends the summary of a doc comment with a full stop.
pub struct PhpdocSummary;

impl Fixer for PhpdocSummary {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocSummaryFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocSummaryFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, end_summary)
    }
}

const SENTENCE_ENDS: &[&str] = &[".", ":", "。", "!", "?", "¡", "¿", "！", "？"];

fn end_summary(doc: &mut Docblock) -> bool {
    if doc.is_single_line() || doc.opens_with_tag() {
        return false;
    }
    let Some(first) = doc.lines.iter().position(|line| !line.is_blank()) else {
        return false;
    };
    let is_summary = |content: &[u8]| {
        let content = trim_space(content);
        !content.is_empty() && !content.starts_with(b"@")
    };
    let len = doc.lines[first..]
        .iter()
        .take_while(|line| is_summary(&line.content))
        .count();
    if len == 0 {
        return false;
    }
    let last = first + len - 1;
    let is_list_title = len > 1 && text(&doc.lines[first].content).ends_with(b":");
    let content = &doc.lines[last].content;
    let end = text(content);
    if is_list_title || is_complete(end) {
        return false;
    }
    let line_break = &content[content.len() - usize::from(content.ends_with(b"\r"))..];
    doc.lines[last].content = [end, b".", line_break].concat();
    true
}

/// The line without the space at its end.
fn text(line: &[u8]) -> &[u8] {
    let is_end = |c: &u8| matches!(c, b' ' | b'\t' | b'\r');
    let len = line.iter().rposition(|c| !is_end(c)).map_or(0, |p| p + 1);
    &line[..len]
}

fn is_complete(text: &[u8]) -> bool {
    SENTENCE_ENDS
        .iter()
        .any(|end| text.ends_with(end.as_bytes()))
        || text
            .to_ascii_lowercase()
            .windows(b"{@inheritdoc}".len())
            .any(|part| part == b"{@inheritdoc}")
}
