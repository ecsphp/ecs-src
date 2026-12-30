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
        normalize_indents(s, s.indent() == "\t")
    }
}

/// Tabs in an indent become four spaces, then with tabs every four spaces become one tab.
fn normalize_indents(s: &mut Stream, with_tabs: bool) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let t = s.at(i);
        let v = match t.kind {
            Kind::Whitespace => indent_whitespace(
                &t.value,
                i > 0 && s.at(i - 1).value.contains(&b'\n'),
                with_tabs,
            ),
            Kind::Comment | Kind::DocComment => indent_comment(&t.value, with_tabs),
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
fn indent_whitespace(v: &[u8], after_line_break: bool, with_tabs: bool) -> Vec<u8> {
    let start = usize::from(!after_line_break);
    let parts: Vec<Vec<u8>> = v
        .split(|&c| c == b'\n')
        .enumerate()
        .map(|(k, part)| {
            let j = leading_blank(part);
            if k < start || j == 0 {
                return part.to_vec();
            }
            let mut out = normalize_indent_tabs(&part[..j]);
            if with_tabs {
                out = replace_spaces(&out);
            }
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
fn indent_comment(v: &[u8], with_tabs: bool) -> Vec<u8> {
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
            if !with_tabs {
                return expanded;
            }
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
