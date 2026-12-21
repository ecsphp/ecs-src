use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Part, split_binary_prefix};

/// Closes heredocs with "EOD", or with a reserved marker like "SQL".
pub struct HeredocClosingMarker;

impl Fixer for HeredocClosingMarker {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/HeredocClosingMarkerFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut start = None;
        for i in 0..s.len() {
            if s.at(i).starts_heredoc() {
                start = Some(i);
            }
            if let Some(first) = start
                && s.at(i).ends_heredoc()
                && matches!(s.at(i).part, Part::Whole | Part::Tail)
            {
                changed |= rename_marker(s, first, i);
                start = None;
            }
        }
        changed
    }
}

const RESERVED: &[&[u8]] = &[
    b"CSS", b"DIFF", b"HTML", b"JS", b"JSON", b"MD", b"PHP", b"PYTHON", b"RST", b"TS", b"SQL",
    b"XML", b"YAML",
];

/// Renames the markers of the heredoc in the tokens start..=end.
fn rename_marker(s: &mut Stream, start: usize, end: usize) -> bool {
    let source: Vec<u8> = s.tokens()[start..=end]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect();
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let (prefix, _) = split_binary_prefix(&source);
    let label_at = prefix.len() + 3;
    let label_at = label_at
        + source[label_at..]
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t'))
            .count();
    let Some(label_end) = source.iter().position(is_break) else {
        return false;
    };
    let tail = &s.at(end).value;
    let Some(closing_at) = tail.iter().rposition(is_break).map(|br| br + 1) else {
        return false;
    };
    let closing = tail[closing_at..].to_vec();
    let body = &source[label_end..source.len() - closing.len()];
    let indent = closing
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    if closing.len() == indent {
        // the heredoc never ends
        return false;
    }
    let marker = new_marker(&closing[indent..], body);

    let mut opening = source[..label_at].to_vec();
    let quote: &[u8] = if source[label_at] == b'\'' { b"'" } else { b"" };
    opening.extend([quote, &marker, quote].concat());
    let tail = [&tail[..closing_at], &closing[..indent], &marker].concat();
    if source[..label_end] == opening && s.at(end).value == tail {
        return false;
    }
    s.set_value(end, tail);
    let head = [&opening, &s.at(start).value[label_end..]].concat();
    s.set_value(start, head);
    true
}

fn new_marker(old: &[u8], body: &[u8]) -> Vec<u8> {
    let name = old.to_ascii_uppercase();
    let underscores = name.iter().rev().take_while(|&&c| c == b'_').count();
    let name = &name[..name.len() - underscores];
    let mut marker = if RESERVED.contains(&name) {
        name.to_vec()
    } else {
        b"EOD".to_vec()
    };
    while would_close(body, &marker) {
        marker.push(b'_');
    }
    marker
}

/// A line of the body starts with the marker.
pub(super) fn would_close(body: &[u8], marker: &[u8]) -> bool {
    body.split(|c| matches!(c, b'\r' | b'\n'))
        .filter_map(|line| line.trim_ascii_start().strip_prefix(marker))
        .any(|rest| {
            !rest
                .first()
                .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric())
        })
}
