use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Part, split_binary_prefix};

/// Closes heredocs with "EOD", or with a reserved marker like "SQL".
#[derive(Clone)]
pub struct HeredocClosingMarker {
    pub closing_marker: Vec<u8>,
    pub reserved: Vec<Vec<u8>>,
    /// Quotes the opening marker of a heredoc: <<<"EOD".
    pub explicit_heredoc_style: bool,
}

impl Default for HeredocClosingMarker {
    fn default() -> Self {
        HeredocClosingMarker {
            closing_marker: b"EOD".to_vec(),
            reserved: RESERVED.iter().map(|m| m.to_vec()).collect(),
            explicit_heredoc_style: false,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(marker) = options.get("closing_marker").and_then(Value::as_str) {
            let marker = if marker.is_empty() { "EOD" } else { marker };
            f.closing_marker = marker.as_bytes().to_vec();
        }
        if let Some(explicit) = options
            .get("explicit_heredoc_style")
            .and_then(Value::as_bool)
        {
            f.explicit_heredoc_style = explicit;
        }
        if let Some(markers) = options
            .get("reserved_closing_markers")
            .and_then(Value::as_array)
        {
            let markers = markers.iter().filter_map(Value::as_str);
            f.reserved = markers.map(|m| m.as_bytes().to_vec()).collect();
        }
        Some(Box::new(f))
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
                changed |= self.rename_marker(s, first, i);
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

impl HeredocClosingMarker {
    /// Renames the markers of the heredoc in the tokens start..=end.
    fn rename_marker(&self, s: &mut Stream, start: usize, end: usize) -> bool {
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
        let marker = self.new_marker(&closing[indent..], body);

        let mut opening = source[..label_at].to_vec();
        let quote: &[u8] = match source[label_at] {
            b'\'' => b"'",
            _ if self.explicit_heredoc_style => b"\"",
            _ => b"",
        };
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

    fn new_marker(&self, old: &[u8], body: &[u8]) -> Vec<u8> {
        let mut name = old.to_ascii_uppercase();
        // the last one wins among markers that differ only in case
        let reserved = |name: &[u8]| {
            let same = |m: &&Vec<u8>| !m.is_empty() && m.to_ascii_uppercase() == name;
            self.reserved.iter().rev().find(same).cloned()
        };
        let mut marker = reserved(&name);
        while marker.is_none() && name.last() == Some(&b'_') {
            name.pop();
            marker = reserved(&name);
        }
        let mut marker = marker.unwrap_or_else(|| self.closing_marker.clone());
        while would_close(body, &marker) {
            marker.push(b'_');
        }
        marker
    }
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
