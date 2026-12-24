use super::no_spaces_after_function_name::opens_array_literal;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Indents the elements of a multi-line array one level deeper than the array.
pub struct ArrayIndentation;

impl Fixer for ArrayIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\ArrayIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/ArrayIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        29
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut last_indent: Vec<u8> = Vec::new();
        let mut line = (Vec::new(), Vec::new());
        let mut scopes: Vec<Scope> = Vec::new();
        for i in 0..s.len() {
            if s.at(i).is_comment() {
                continue;
            }
            if let Some(end) = array_end(s, i) {
                scopes.push(Scope {
                    end,
                    indent: last_indent.clone(),
                    moved_to: None,
                });
                continue;
            }
            let has_newline = s.at(i).has_newline();
            let v = if has_newline {
                s.at(i).value.to_vec()
            } else {
                Vec::new()
            };
            let is_space = s.kind(i) == Kind::Whitespace;
            if is_space && has_newline {
                last_indent = indent_of(&v).to_vec();
            } else if s.kind(i) == Kind::InlineHtml && has_newline {
                let indent = v.rsplit(|&c| c == b'\n').next().unwrap_or_default();
                let len = indent
                    .iter()
                    .take_while(|c| matches!(c, b' ' | b'\t'))
                    .count();
                last_indent = indent[..len].to_vec();
            }
            let Some(scope) = scopes.last() else {
                continue;
            };
            if is_space && has_newline {
                let new = if let Some(new_indent) = &scope.moved_to {
                    with_moved_indent(&v, &scope.indent, new_indent)
                } else {
                    let holds_more = (i + 1..scope.end).any(|k| {
                        !s.at(k).is_trivia()
                            || (s.kind(k) == Kind::Whitespace && s.at(k).has_newline())
                    });
                    let level: &[u8] = if holds_more {
                        s.indent().as_bytes()
                    } else {
                        b""
                    };
                    let new = with_indent(&v, &[&scope.indent, level].concat());
                    line = (indent_of(&v).to_vec(), indent_of(&new).to_vec());
                    new
                };
                last_indent = indent_of(&new).to_vec();
                if new != v {
                    s.set_value(i, new);
                    changed = true;
                }
            } else if is_space {
                continue;
            } else if i == scope.end {
                while scopes.last().is_some_and(|scope| scope.end == i) {
                    scopes.pop();
                }
            } else if scope.moved_to.is_none() && !s.is_punct(Some(i), b",") {
                let end = element_end(s, i, scope.end);
                if end != i {
                    scopes.push(Scope {
                        end,
                        indent: line.0.clone(),
                        moved_to: Some(line.1.clone()),
                    });
                }
            }
        }
        changed
    }
}

/// An array, or one of its elements when its line has moved to an indentation.
struct Scope {
    end: usize,
    indent: Vec<u8>,
    moved_to: Option<Vec<u8>>,
}

/// The end of the array that opens at i.
fn array_end(s: &Stream, i: usize) -> Option<usize> {
    let opens = if s.is_punct(Some(i), b"[") {
        opens_array_literal(s, i)
    } else {
        s.is_punct(Some(i), b"(") && s.is_any_keyword(s.prev_meaningful(i), &[b"array", b"list"])
    };
    s.match_forward(i).filter(|_| opens)
}

/// What follows the last line break.
fn indent_of(v: &[u8]) -> &[u8] {
    v.rsplit(|&c| c == b'\n').next().unwrap_or_default()
}

fn with_indent(v: &[u8], indent: &[u8]) -> Vec<u8> {
    match v.iter().rposition(|&c| c == b'\n') {
        Some(line_break) => [&v[..=line_break], indent].concat(),
        None => v.to_vec(),
    }
}

/// Swaps the start of the indentation, when it is the old one.
fn with_moved_indent(v: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
    match indent_of(v).strip_prefix(old) {
        Some(rest) => with_indent(v, &[new, rest].concat()),
        None => v.to_vec(),
    }
}

/// The last token of the element that starts at i.
fn element_end(s: &Stream, i: usize, array_end: usize) -> usize {
    let mut end = array_end;
    let mut k = i + 1;
    while k < array_end {
        if s.is_punct(Some(k), b",") {
            end = k;
            break;
        }
        // None for a token that opens nothing
        k = s.match_forward(k).unwrap_or(k) + 1;
    }
    s.prev_meaningful(end).unwrap_or(i)
}
