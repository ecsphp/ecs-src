use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::is_blank;
use crate::sniff_options::flag;
use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::{Kind, Token};

/// Removes whitespace at the end of lines and around the code of the file, and
/// extra blank lines in functions.
#[derive(Default)]
pub struct SuperfluousWhitespaceSniff {
    pub ignore_blank_lines: bool,
}

impl Fixer for SuperfluousWhitespaceSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/SuperfluousWhitespaceSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            ignore_blank_lines: flag(options, "ignoreBlankLines", self.ignore_blank_lines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = trim_line_ends(s, self.ignore_blank_lines);
        changed |= !self.ignore_blank_lines && remove_blank_lines(s);
        changed |= trim_start(s);
        changed |= trim_end(s);
        changed
    }
}

fn trim_line_ends(s: &mut Stream, ignores_blank_lines: bool) -> bool {
    let mut changed = false;
    let end = file_line_end(s);
    let last = s.len().saturating_sub(1);
    for i in 0..s.len() {
        let t = s.at(i);
        // the spaces after a line comment are a part of it in PHP_CodeSniffer
        let comment = match i.checked_sub(1).map(|before| s.at(before)) {
            Some(before) if t.kind == Kind::Whitespace && before.is_line_comment() => before,
            _ => t,
        };
        if !t.is_trivia() || (comment.is_comment() && is_phpcs_annotation(&comment.value)) {
            continue;
        }
        let mut v = if ignores_blank_lines && t.kind == Kind::Whitespace {
            // the first line goes on from the token before
            let end = t.value.iter().position(|c| matches!(c, b'\n' | b'\r'));
            let starts_line = i > 0 && s.at(i - 1).value.ends_with(b"\n");
            let end = end.filter(|_| !starts_line).unwrap_or(0);
            [
                &trim_before_breaks(&t.value[..=end.min(t.value.len() - 1)])[..],
                &t.value[(end + 1).min(t.value.len())..],
            ]
            .concat()
        } else {
            trim_before_breaks(&t.value)
        };
        let len = v.iter().rposition(|&c| !is_blank(c)).map_or(0, |at| at + 1);
        if i == last && len < v.len() {
            v.truncate(len);
            v.extend_from_slice(end);
        } else if t.is_line_comment() {
            v.truncate(len);
        }
        if v != t.value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

/// "\r\n" if the first token with a line break has one, else "\n".
fn file_line_end(s: &Stream) -> &'static [u8] {
    let first = s.tokens().iter().find(|t| t.value.contains(&b'\n'));
    if first.is_some_and(|t| has_crlf(&t.value)) {
        b"\r\n"
    } else {
        b"\n"
    }
}

fn has_crlf(v: &[u8]) -> bool {
    v.windows(2).any(|w| w == b"\r\n")
}

/// "phpcs:ignore" and the like, which PHP_CodeSniffer does not see as comments.
fn is_phpcs_annotation(v: &[u8]) -> bool {
    let skip = |c: &u8| matches!(c, b' ' | b'\t' | b'/' | b'*' | b'#');
    let start = v.iter().position(|c| !skip(c)).unwrap_or(v.len());
    let text = v[start..].strip_prefix(b"@").unwrap_or(&v[start..]);
    text.get(..6)
        .is_some_and(|name| name.eq_ignore_ascii_case(b"phpcs:"))
}

fn trim_before_breaks(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for &c in v {
        if matches!(c, b'\n' | b'\r') {
            while out.last().is_some_and(|&c| is_blank(c)) {
                out.pop();
            }
        }
        out.push(c);
    }
    out
}

/// Leaves one blank line of several in a row in functions.
fn remove_blank_lines(s: &mut Stream) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let v = &s.at(i).value;
        if s.kind(i) != Kind::Whitespace
            || v.iter().filter(|&&c| c == b'\n').count() < 3
            || !is_in_function(s, i)
        {
            continue;
        }
        let end: &[u8] = if has_crlf(v) { b"\r\n" } else { b"\n" };
        let indent = v.iter().rposition(|&c| c == b'\n').map_or(0, |at| at + 1);
        s.set_value(i, [end, end, &v[indent..]].concat());
        changed = true;
    }
    changed
}

/// The token at i is in a function, and not directly in an anonymous class.
fn is_in_function(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    let mut is_innermost = true;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth > 0 {
                depth -= 1;
                continue;
            }
            let owner = s.brace_owner(j);
            if s.is_keyword(owner, b"function") {
                return true;
            }
            if is_innermost
                && s.is_keyword(owner, b"class")
                && s.is_keyword(owner.and_then(|o| s.prev_meaningful(o)), b"new")
            {
                return false;
            }
            is_innermost = false;
        }
    }
    false
}

/// Removes whitespace before the first open tag, unless that is "<?=".
fn trim_start(s: &mut Stream) -> bool {
    let open = s.tokens().iter().position(|t| t.kind == Kind::OpenTag);
    let Some(open) = open.filter(|&o| o > 0 && s.at(o).value != b"<?=") else {
        return false;
    };
    if !is_blank_html(&s.tokens()[..open]) {
        return false;
    }
    s.replace_range(0, open - 1, Vec::new());
    true
}

/// Removes whitespace after the last "?>", but for the line break that PHP
/// lexes as part of it.
fn trim_end(s: &mut Stream) -> bool {
    let close = s.tokens().iter().rposition(|t| t.kind == Kind::CloseTag);
    let Some(start) = close.map(|c| c + 1).filter(|&n| n < s.len()) else {
        return false;
    };
    if !is_blank_html(&s.tokens()[start..]) {
        return false;
    }
    let html = s.tokens()[start..]
        .iter()
        .flat_map(|t| t.value.iter().copied())
        .collect::<Vec<_>>();
    let kept = match html.as_slice() {
        [b'\r', b'\n', ..] => 2,
        [b'\r' | b'\n', ..] => 1,
        _ => 0,
    };
    if kept == html.len() {
        return false;
    }
    s.set_value(start, &html[..kept]);
    if start + 1 < s.len() {
        s.replace_range(start + 1, s.len() - 1, Vec::new());
    }
    true
}

fn is_blank_html(tokens: &[Token]) -> bool {
    tokens
        .iter()
        .all(|t| t.kind == Kind::InlineHtml && trim_space(&t.value).is_empty())
}
