use super::no_whitespace_before_comma_in_array::{Square, is_dynamic_brace, square_kinds};
use crate::array_items::{break_arguments, ends_line, line_indent, set_space_after, top_level};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Spaces the commas of arguments and parameters: "foo($a ,$b)" -> "foo($a, $b)".
/// Lists that span lines get one argument per line.
pub struct MethodArgumentSpace;

impl Fixer for MethodArgumentSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/MethodArgumentSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        30
    }

    fn fix(&self, s: &mut Stream) -> bool {
        break_lists(s) | break_after_attributes(s) | fix_commas(s)
    }
}

fn break_lists(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        let is_list = s.is_punct(Some(open), b"(")
            && (has_arguments(s, open)
                || s.is_any_punct(s.prev_meaningful(open), &[b"!", b"&&", b"||"]));
        if is_list
            && let Some(close) = s.match_forward(open)
            && s.next_meaningful(open) != Some(close)
            && spans_lines(s, open, close)
            && !starts_in_string(s, open)
        {
            changed |= break_arguments(s, open, close);
        }
        open += 1;
    }
    changed
}

/// A parameter goes to the line after its attributes.
fn break_after_attributes(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        if s.is_punct(Some(open), b"(")
            && has_arguments(s, open)
            && let Some(close) = s.match_forward(open)
            && spans_lines(s, open, close)
        {
            let attributes: Vec<usize> = top_level(s, open, close)
                .filter(|&i| s.kind(i) == Kind::AttributeStart)
                .collect();
            for i in attributes.into_iter().rev() {
                let line_break = [b"\n", line_indent(s, i).as_slice()].concat();
                if let Some(end) = s.attribute_end(i) {
                    changed |= set_space_after(s, end, &line_break);
                }
            }
        }
        open += 1;
    }
    changed
}

/// The "(" at open has the arguments or parameters of a function or class.
fn has_arguments(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return false;
    };
    match s.kind(p) {
        Kind::Ident => !is_construct(s, p),
        Kind::Variable => true,
        Kind::Punct => s.is_any_punct(Some(p), &[b")", b"]", b"}"]),
        Kind::Keyword => s.is_any_keyword(Some(p), &[b"function", b"fn", b"class", b"use"]),
        _ => false,
    }
}

/// eval, exit and die, unless they are the name of a method.
fn is_construct(s: &Stream, i: usize) -> bool {
    let name = s.at(i).value.to_ascii_lowercase();
    matches!(name.as_slice(), b"eval" | b"exit" | b"die")
        && !s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"])
}

/// A line break is next to the parentheses, after a comma or in an attribute.
fn spans_lines(s: &Stream, open: usize, close: usize) -> bool {
    let has_break =
        |i: usize| i > open && i < close && s.kind(i) == Kind::Whitespace && s.at(i).has_newline();
    let breaks_after = |i: usize| match s.kind(i) {
        Kind::AttributeStart => s
            .attribute_end(i)
            .is_some_and(|end| s.tokens()[i..end].iter().any(|t| t.value.contains(&b'\n'))),
        _ => s.is_punct(Some(i), b",") && has_break(i + 1),
    };
    let mut attribute_end = 0;
    has_break(open + 1)
        || has_break(close - 1)
        || top_level(s, open, close).any(|i| {
            if i <= attribute_end {
                return false;
            }
            if s.kind(i) == Kind::AttributeStart {
                attribute_end = s.attribute_end(i).unwrap_or(i);
            }
            breaks_after(i)
        })
}

/// The line of the token at i starts in a string or in HTML, so it has no indentation.
fn starts_in_string(s: &Stream, i: usize) -> bool {
    s.tokens()[..i]
        .iter()
        .rev()
        .find(|t| match t.kind {
            Kind::Whitespace | Kind::InlineHtml => t.value.contains(&b'\n'),
            Kind::String => breaks_text(t),
            _ => false,
        })
        .is_some_and(|t| t.kind != Kind::Whitespace)
}

/// A line break is in a string that PHP lexes as more than one token.
fn breaks_text(t: &Token) -> bool {
    let (_, text) = split_binary_prefix(&t.value);
    let breaks = text.iter().filter(|&&c| c == b'\n').count();
    if t.starts_heredoc() {
        // the first one is part of the opening token
        return breaks > 1;
    }
    let is_one_token =
        t.part == Part::Whole && !t.is_shell_exec() && !text.windows(2).any(|part| part == b"${");
    breaks > 0 && !is_one_token
}

/// What a bracket means for the commas directly in it.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Arguments,
    Other,
}

enum Edit {
    Drop,
    Set,
    Insert,
}

fn fix_commas(s: &mut Stream) -> bool {
    let mut scopes: Vec<Scope> = Vec::new();
    let mut edits = Vec::new();
    for (i, square) in square_kinds(s).into_iter().enumerate() {
        if s.kind(i) != Kind::Punct {
            continue;
        }
        let in_arguments = scopes.last() == Some(&Scope::Arguments);
        let is_arguments = match s.at(i).value.as_slice() {
            b"(" => spaces_commas(s, i),
            // PHP-CS-Fixer only skips arrays and "{...}" blocks
            b"[" => in_arguments && square != Square::Array,
            b"{" => in_arguments && is_dynamic_brace(s, i),
            b")" | b"]" | b"}" => {
                scopes.pop();
                continue;
            }
            b"," if in_arguments => {
                fix_comma(s, i, &mut edits);
                continue;
            }
            _ => continue,
        };
        scopes.push(match is_arguments {
            true => Scope::Arguments,
            false => Scope::Other,
        });
    }
    for (i, edit) in edits.iter().rev() {
        match edit {
            Edit::Drop => s.remove_at(*i),
            Edit::Set => s.set_value(*i, b" "),
            Edit::Insert => s.insert_at(*i, Token::new(Kind::Whitespace, b" ")),
        }
    }
    !edits.is_empty()
}

/// Any "(" but the ones of keywords like if and array.
fn spaces_commas(s: &Stream, open: usize) -> bool {
    const KEYWORDS: &[&[u8]] = &[b"list", b"function", b"fn", b"class", b"use"];
    s.prev_meaningful(open).is_some_and(|p| match s.kind(p) {
        Kind::Keyword => s.is_any_keyword(Some(p), KEYWORDS),
        Kind::Ident => !is_construct(s, p),
        _ => true,
    })
}

fn fix_comma(s: &Stream, i: usize, edits: &mut Vec<(usize, Edit)>) {
    if s.is_inline_space(i - 1) {
        // PHP before 7.3 needs the line break after a heredoc
        let stays = s.prev_non_whitespace(i).is_some_and(|p| {
            s.at(p).is_comment() || s.is_punct(Some(p), b",") || s.at(p).ends_heredoc()
        });
        if !stays {
            edits.push((i - 1, Edit::Drop));
        }
    }
    if s.is_inline_space(i + 1) {
        if s.at(i + 1).value != b" " && !ends_line(s, i + 2) {
            edits.push((i + 1, Edit::Set));
        }
    } else if i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace && !ends_line(s, i + 1) {
        edits.push((i + 1, Edit::Insert));
    }
}
