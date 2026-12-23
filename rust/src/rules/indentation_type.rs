use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Converts tabs in indentation to four spaces, or four spaces to tabs for a tab indent.
pub struct IndentationType;

impl Fixer for IndentationType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\IndentationTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/IndentationTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        50
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if s.indent() == "\t" {
            return indent_with_tabs(s);
        }
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.value.contains(&b'\t') || !t.is_trivia() {
                continue;
            }
            let v = expand_tabs(&t.value, t.kind == Kind::Whitespace);
            if v != t.value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Expands the leading tabs of each line but the first, or all tabs of it.
fn expand_tabs(v: &[u8], all: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let (mut in_first_line, mut in_indent) = (true, false);
    for &c in v {
        in_indent = c == b'\n' || (in_indent && matches!(c, b' ' | b'\t'));
        in_first_line &= c != b'\n';
        if c == b'\t' && !in_first_line && (in_indent || all) {
            out.extend_from_slice(b"    ");
        } else {
            out.push(c);
        }
    }
    out
}

/// Tabs in an indent are normalized to four spaces, then every four spaces become one tab.
fn indent_with_tabs(s: &mut Stream) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let t = s.at(i);
        let v = match t.kind {
            Kind::Whitespace => {
                tab_indent_whitespace(&t.value, i > 0 && s.at(i - 1).value.contains(&b'\n'))
            }
            Kind::Comment | Kind::DocComment => tab_indent_comment(&t.value),
            _ => continue,
        };
        if v != s.at(i).value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

/// Rewrites the indent after each line break; the first segment is an indent too
/// when the previous token ended the line.
fn tab_indent_whitespace(v: &[u8], after_line_break: bool) -> Vec<u8> {
    let start = usize::from(!after_line_break);
    let parts: Vec<Vec<u8>> = v
        .split(|&c| c == b'\n')
        .enumerate()
        .map(|(k, part)| {
            let j = leading_blank(part);
            if k < start || j == 0 {
                return part.to_vec();
            }
            let mut out = replace_spaces(&normalize_indent_tabs(&part[..j]));
            out.extend_from_slice(&part[j..]);
            out
        })
        .collect();
    parts.join(&b'\n')
}

/// Preg::replace('/(?:(?<! ) {1,3})?\t/', '    ', $indent): a tab, with up to
/// three spaces before it that follow no other space, becomes four spaces.
fn normalize_indent_tabs(indent: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(indent.len());
    let mut p = 0;
    while p < indent.len() {
        if p == 0 || indent[p - 1] != b' ' {
            let mut n = 0;
            while n < 3 && p + n < indent.len() && indent[p + n] == b' ' {
                n += 1;
            }
            if n > 0 && p + n < indent.len() && indent[p + n] == b'\t' {
                out.extend_from_slice(b"    ");
                p += n + 1;
                continue;
            }
        }
        if indent[p] == b'\t' {
            out.extend_from_slice(b"    ");
        } else {
            out.push(indent[p]);
        }
        p += 1;
    }
    out
}

/// Ports fixIndentInComment: tabs in each line's leading whitespace become four
/// spaces, then each leading run of four spaces a tab.
fn tab_indent_comment(v: &[u8]) -> Vec<u8> {
    let lines: Vec<Vec<u8>> = v
        .split(|&c| c == b'\n')
        .map(|line| {
            let mut line = line.to_vec();
            // '/^(?:(?<! ) {1,3})?\t/m' until nothing matches
            loop {
                let n = line.iter().take(3).take_while(|&&c| c == b' ').count();
                if line.get(n) != Some(&b'\t') {
                    break;
                }
                line.splice(..=n, *b"    ");
            }
            // '/^(\ +)?\t/m' until nothing matches
            let j = leading_blank(&line);
            let mut expanded: Vec<u8> = Vec::with_capacity(line.len());
            for &c in &line[..j] {
                if c == b'\t' {
                    expanded.extend_from_slice(b"    ");
                } else {
                    expanded.push(c);
                }
            }
            expanded.extend_from_slice(&line[j..]);
            // '/^(?:    )+/m' to tabs
            let mut j = 0;
            while expanded[j..].starts_with(b"    ") {
                j += 4;
            }
            let mut out = vec![b'\t'; j / 4];
            out.extend_from_slice(&expanded[j..]);
            out
        })
        .collect();
    lines.join(&b'\n')
}

fn leading_blank(v: &[u8]) -> usize {
    v.iter().take_while(|&&c| matches!(c, b' ' | b'\t')).count()
}

/// strings.ReplaceAll(v, "    ", "\t").
fn replace_spaces(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut p = 0;
    while p < v.len() {
        if v[p..].starts_with(b"    ") {
            out.push(b'\t');
            p += 4;
        } else {
            out.push(v[p]);
            p += 1;
        }
    }
    out
}
