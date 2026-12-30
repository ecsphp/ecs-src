use super::no_whitespace_before_comma_in_array::{Square, is_dynamic_brace, square_kinds};
use crate::array_items::{
    break_arguments, ends_line, is_array_literal, line_indent, set_space_after, top_level,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Spaces the commas of arguments and parameters: "foo($a ,$b)" -> "foo($a, $b)".
/// Lists that span lines get one argument per line.
#[derive(Clone, Copy)]
pub struct MethodArgumentSpace {
    pub on_multiline: OnMultiline,
    pub keep_multiple_spaces_after_comma: bool,
    /// after_heredoc off: the space between a heredoc and its comma stays
    pub keep_space_after_heredoc: bool,
    /// after_heredoc on: the comma goes to the line of the heredoc end
    pub pull_comma_after_heredoc: bool,
    pub attribute_placement: AttributePlacement,
}

#[derive(Clone, Copy, PartialEq)]
pub enum OnMultiline {
    EnsureFullyMultiline,
    EnsureSingleLine,
    EnsureSingleLineForSingleArgument,
    Ignore,
}

#[derive(Clone, Copy, PartialEq)]
pub enum AttributePlacement {
    Standalone,
    SameLine,
    Ignore,
}

impl Default for MethodArgumentSpace {
    fn default() -> Self {
        MethodArgumentSpace {
            on_multiline: OnMultiline::EnsureFullyMultiline,
            keep_multiple_spaces_after_comma: false,
            keep_space_after_heredoc: true,
            pull_comma_after_heredoc: false,
            attribute_placement: AttributePlacement::Standalone,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("on_multiline").and_then(Value::as_str) {
            f.on_multiline = match v {
                "ignore" => OnMultiline::Ignore,
                "ensure_single_line" => OnMultiline::EnsureSingleLine,
                "ensure_single_line_for_single_argument" => {
                    OnMultiline::EnsureSingleLineForSingleArgument
                }
                _ => OnMultiline::EnsureFullyMultiline,
            };
        }
        if let Some(v) = options
            .get("keep_multiple_spaces_after_comma")
            .and_then(Value::as_bool)
        {
            f.keep_multiple_spaces_after_comma = v;
        }
        if let Some(v) = options.get("after_heredoc").and_then(Value::as_bool) {
            f.keep_space_after_heredoc = !v;
            f.pull_comma_after_heredoc = v;
        }
        if let Some(v) = options.get("attribute_placement").and_then(Value::as_str) {
            f.attribute_placement = match v {
                "same_line" => AttributePlacement::SameLine,
                "ignore" => AttributePlacement::Ignore,
                _ => AttributePlacement::Standalone,
            };
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        s.fold_tag_space();
        let mut changed = match self.on_multiline {
            OnMultiline::Ignore => false,
            OnMultiline::EnsureSingleLine => {
                join_lists(s, self.keep_multiple_spaces_after_comma)
                    | join_attribute_arguments(s, false)
            }
            OnMultiline::EnsureSingleLineForSingleArgument => {
                join_single_arguments(s)
                    | join_attribute_arguments(s, true)
                    | place_attributes(s, self.attribute_placement)
            }
            OnMultiline::EnsureFullyMultiline => {
                break_lists(s) | place_attributes(s, self.attribute_placement)
            }
        };
        changed |= self.fix_commas(s);
        s.unfold_tag_space();
        changed
    }
}

fn break_lists(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        let is_list = s.is_punct(Some(open), b"(") && opens_breakable_list(s, open);
        if is_list
            && let Some(close) = s.match_forward(open)
            && s.next_meaningful(open) != Some(close)
            && is_multiline(s, open, close)
            && !starts_in_string(s, open)
        {
            changed |= break_arguments(s, open, close);
        }
        open += 1;
    }
    changed
}

/// A parameter goes to the line after its attributes, or with same_line on
/// the line of them.
fn place_attributes(s: &mut Stream, placement: AttributePlacement) -> bool {
    if placement == AttributePlacement::Ignore {
        return false;
    }
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        if s.is_punct(Some(open), b"(")
            && opens_breakable_list(s, open)
            && let Some(close) = s.match_forward(open)
            && is_multiline(s, open, close)
        {
            let attributes: Vec<usize> = top_level(s, open, close)
                .filter(|&i| s.kind(i) == Kind::AttributeStart)
                .collect();
            for i in attributes.into_iter().rev() {
                let space = match placement {
                    AttributePlacement::SameLine => b" ".to_vec(),
                    _ => [b"\n", line_indent(s, i).as_slice()].concat(),
                };
                if let Some(end) = s.attribute_end(i) {
                    changed |= set_space_after(s, end, &space);
                }
            }
        }
        open += 1;
    }
    changed
}

/// The "(" at open has the arguments or parameters of a function or class.
/// Like PHP-CS-Fixer, any "(" that does not follow a keyword, a grouping one
/// too; the parentheses of list() keep their lines.
fn opens_breakable_list(s: &Stream, open: usize) -> bool {
    if s.is_cast_paren(open) {
        return false;
    }
    let Some(p) = s.prev_meaningful(open) else {
        return true;
    };
    match s.kind(p) {
        Kind::Keyword => {
            s.is_member_name(p)
                || s.is_any_keyword(Some(p), &[b"function", b"fn", b"class", b"use"])
        }
        Kind::Ident => !is_construct(s, p),
        _ => true,
    }
}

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

/// Like MethodArgumentSpaceFixer::fixFunction(): a line break next to the
/// parentheses, comments aside, or after a comma outside the nested blocks.
fn is_multiline(s: &Stream, open: usize, close: usize) -> bool {
    let breaks = |i: usize| s.kind(i) == Kind::Whitespace && s.at(i).has_newline();
    let first = (open + 1..close.saturating_sub(1)).find(|&i| !s.at(i).is_comment());
    let last = (open + 2..close).rev().find(|&i| !s.at(i).is_comment());
    if first.is_some_and(breaks) || last.is_some_and(breaks) {
        return true;
    }
    let mut i = close;
    while i > open + 1 {
        i -= 1;
        let closes_block = s.is_any_punct(Some(i), &[b")", b"}"])
            || (s.is_punct(Some(i), b"]")
                && s.match_backward(i).is_some_and(|o| is_array_literal(s, o)));
        if closes_block {
            i = s.match_backward(i).unwrap_or(i);
        } else if s.is_punct(Some(i), b",")
            && i + 1 < s.len()
            && s.at(i + 1).value.contains(&b'\n')
            && s.kind(i + 1) == Kind::Whitespace
        {
            return true;
        }
    }
    false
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

impl MethodArgumentSpace {
    fn fix_commas(&self, s: &mut Stream) -> bool {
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
                    self.fix_comma(s, i, &mut edits);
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

    fn fix_comma(&self, s: &Stream, i: usize, edits: &mut Vec<(usize, Edit)>) {
        let follows_heredoc = || {
            s.prev_non_whitespace(i)
                .is_some_and(|p| s.at(p).ends_heredoc())
        };
        if s.is_inline_space(i - 1) {
            // PHP before 7.3 needs the line break after a heredoc
            let stays = s.prev_non_whitespace(i).is_some_and(|p| {
                s.at(p).is_comment()
                    || s.is_punct(Some(p), b",")
                    || (self.keep_space_after_heredoc && s.at(p).ends_heredoc())
            });
            if !stays {
                edits.push((i - 1, Edit::Drop));
            }
        } else if self.pull_comma_after_heredoc
            && s.kind(i - 1) == Kind::Whitespace
            && follows_heredoc()
        {
            edits.push((i - 1, Edit::Drop));
        }
        if s.is_inline_space(i + 1) {
            if s.at(i + 1).value != b" "
                && !self.keep_multiple_spaces_after_comma
                && !ends_line(s, i + 2)
            {
                edits.push((i + 1, Edit::Set));
            }
        } else if i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace && !ends_line(s, i + 1) {
            edits.push((i + 1, Edit::Insert));
        }
    }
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

/// on_multiline ensure_single_line: an argument list that spans lines goes on one.
fn join_lists(s: &mut Stream, keep_multiple_spaces: bool) -> bool {
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        if s.is_punct(Some(open), b"(")
            && let Some(close) = s.match_forward(open)
            && spans_lines(s, open, close)
            && has_arguments(s, open)
            && !top_level(s, open, close).any(|i| s.at(i).is_line_comment())
        {
            changed |= join_list(s, open, close, keep_multiple_spaces);
        }
        open += 1;
    }
    changed
}

/// Removes the line breaks directly in the parentheses.
fn join_list(s: &mut Stream, open: usize, close: usize, keep_multiple_spaces: bool) -> bool {
    let mut changed = false;
    let mut depth = 0;
    for j in (open + 1..close).rev() {
        if s.kind(j) == Kind::Punct {
            match s.at(j).value.as_slice() {
                b")" | b"]" | b"}" => depth += 1,
                b"(" | b"[" | b"{" => depth -= 1,
                _ => {}
            }
            continue;
        }
        if depth != 0 || s.kind(j) != Kind::Whitespace || !s.at(j).has_newline() {
            continue;
        }
        let prev = s.prev_non_whitespace(j);
        if prev == Some(open) || s.next_non_whitespace(j) == Some(close) {
            s.remove_at(j);
        } else if keep_multiple_spaces && prev.is_some_and(|p| s.at(p).value == b",") {
            // the indentation stays
            let v = &s.at(j).value;
            let br = v.iter().rposition(|&c| c == b'\n').unwrap_or(0);
            let indent = v[br + 1..].to_vec();
            s.set_value(j, indent);
        } else {
            s.set_value(j, b" ");
        }
        changed = true;
    }
    changed
}

/// on_multiline ensure_single_line_for_single_argument: a list that spans lines
/// goes on one line when it has one argument, else one argument per line.
fn join_single_arguments(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut open = 0;
    while open < s.len() {
        if s.is_punct(Some(open), b"(")
            && let Some(close) = s.match_forward(open)
            && spans_lines(s, open, close)
            && has_arguments(s, open)
            && s.next_meaningful(open) != Some(close)
        {
            if argument_count(s, open, close) == 1 {
                changed |= join_single_argument(s, open, close);
            } else if !starts_in_string(s, open) {
                changed |= break_arguments(s, open, close);
            }
        }
        open += 1;
    }
    changed
}

/// The arguments without a trailing comma.
fn argument_count(s: &Stream, open: usize, close: usize) -> usize {
    let mut count = 1;
    let mut depth = 0;
    let mut j = open + 1;
    while j < close {
        if s.kind(j) == Kind::AttributeStart {
            j = s.attribute_end(j).filter(|&end| end > j).unwrap_or(j) + 1;
            continue;
        }
        if s.kind(j) == Kind::Punct {
            match s.at(j).value.as_slice() {
                b"(" | b"[" | b"{" => depth += 1,
                b")" | b"]" | b"}" => depth -= 1,
                b"," if depth == 0 && s.next_meaningful(j) != Some(close) => count += 1,
                _ => {}
            }
        }
        j += 1;
    }
    count
}

/// The argument spans lines itself: a comment or a line break not next to
/// the parentheses.
fn argument_spans_lines(s: &Stream, open: usize, close: usize) -> bool {
    let mut i = open + 1;
    while i < close {
        let t = s.at(i);
        if t.is_comment() {
            return true;
        }
        if i != open + 1 && i != close - 1 {
            if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
                if let Some(c) = s.match_forward(i) {
                    i = c;
                }
            } else if t.kind == Kind::Whitespace && t.has_newline() {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn join_single_argument(s: &mut Stream, open: usize, close: usize) -> bool {
    if argument_spans_lines(s, open, close) {
        return false;
    }
    let mut changed = false;
    let mut i = close - 1;
    while i > open {
        if s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
            if let Some(o) = s.match_backward(i) {
                i = o;
            }
        } else if s.kind(i) == Kind::Whitespace
            && !(s.kind(i - 1) == Kind::Comment && !s.at(i - 1).value.starts_with(b"/*"))
        {
            let joined = without_line_breaks(&s.at(i).value);
            if joined != s.at(i).value {
                s.set_value(i, joined);
                changed = true;
            }
        }
        i -= 1;
    }
    changed
}

/// Removes each line break with the blanks after it.
fn without_line_breaks(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if matches!(v[i], b'\n' | b'\r') {
            while i < v.len() && matches!(v[i], b'\n' | b'\r') {
                i += 1;
            }
            while i < v.len() && matches!(v[i], b' ' | b'\t') {
                i += 1;
            }
            continue;
        }
        out.push(v[i]);
        i += 1;
    }
    out
}

/// Puts the arguments of an attribute that spans lines on one line, or with
/// single_only only a single argument. Works on the text, as blink does.
fn join_attribute_arguments(s: &mut Stream, single_only: bool) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        if s.kind(i) != Kind::AttributeStart {
            i += 1;
            continue;
        }
        let Some(end) = s.attribute_end(i) else {
            i += 1;
            continue;
        };
        let text: Vec<u8> = s.tokens()[i..=end]
            .iter()
            .flat_map(|t| t.value.iter().copied())
            .collect();
        if text.contains(&b'\n')
            && let Some(joined) = join_attribute_text(&text, single_only).filter(|j| *j != text)
        {
            let source = [b"<?php ".as_slice(), &joined].concat();
            let tokens = lex(&source);
            let start = tokens
                .iter()
                .position(|t| t.kind == Kind::AttributeStart)
                .unwrap_or(0);
            s.replace_range(i, end, tokens[start..].to_vec());
            changed = true;
            i = s.attribute_end(i).unwrap_or(i);
        }
        i += 1;
    }
    changed
}

/// The attribute text with the arguments of its first "(...)" on one line.
fn join_attribute_text(attribute: &[u8], single_only: bool) -> Option<Vec<u8>> {
    let open = attribute.iter().position(|&c| c == b'(')?;
    let close = matching_paren(attribute, open)?;
    let (arguments, trailing_comma) = split_arguments(&attribute[open + 1..close]);
    if arguments.is_empty() || (single_only && arguments.len() != 1) {
        return None;
    }
    let mut joined = attribute[..=open].to_vec();
    joined.extend(arguments.join(&b", "[..]));
    if trailing_comma {
        joined.push(b',');
    }
    joined.extend(&attribute[close..]);
    Some(joined)
}

/// The ")" of the "(" at open; brackets in heredocs do not count.
fn matching_paren(text: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut j = open;
    while j < text.len() {
        if text[j..].starts_with(b"<<<")
            && let Some(end) = heredoc_end(text, j).filter(|&end| end > j)
        {
            j = end;
            continue;
        }
        match text[j] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Just past the closing label of the heredoc or nowdoc at start.
fn heredoc_end(text: &[u8], start: usize) -> Option<usize> {
    let is_label = |c: u8| c == b'_' || c.is_ascii_alphanumeric();
    let mut i = start + 3;
    while i < text.len() && matches!(text[i], b' ' | b'\t') {
        i += 1;
    }
    let quote = (i < text.len() && matches!(text[i], b'\'' | b'"')).then(|| text[i]);
    if quote.is_some() {
        i += 1;
    }
    let label_start = i;
    while i < text.len() && is_label(text[i]) {
        i += 1;
    }
    let label = &text[label_start..i];
    if label.is_empty() {
        return None;
    }
    if let Some(quote) = quote {
        if text.get(i) != Some(&quote) {
            return None;
        }
        i += 1;
    }
    loop {
        let line_start = i + text[i..].iter().position(|&c| c == b'\n')? + 1;
        let mut j = line_start;
        while j < text.len() && matches!(text[j], b' ' | b'\t') {
            j += 1;
        }
        if text[j..].starts_with(label) {
            let after = j + label.len();
            if after >= text.len() || !is_label(text[after]) {
                return Some(after);
            }
        }
        i = line_start;
    }
}

/// The trimmed arguments split on the commas directly in the list, and
/// whether it ends with a comma.
fn split_arguments(inner: &[u8]) -> (Vec<&[u8]>, bool) {
    let mut arguments = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut quote = None;
    let mut j = 0;
    while j < inner.len() {
        let c = inner[j];
        if let Some(q) = quote {
            if c == b'\\' {
                j += 1;
            } else if c == q {
                quote = None;
            }
            j += 1;
            continue;
        }
        if inner[j..].starts_with(b"<<<")
            && let Some(end) = heredoc_end(inner, j).filter(|&end| end > j)
        {
            j = end;
            continue;
        }
        match c {
            b'\'' | b'"' => quote = Some(c),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                arguments.push(inner[start..j].trim_ascii());
                start = j + 1;
            }
            _ => {}
        }
        j += 1;
    }
    let last = inner[start..].trim_ascii();
    let trailing_comma = last.is_empty() && !arguments.is_empty();
    if !last.is_empty() {
        arguments.push(last);
    }
    (arguments, trailing_comma)
}
