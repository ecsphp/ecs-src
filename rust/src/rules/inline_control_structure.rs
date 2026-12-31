use crate::calls::relex;
use crate::class_statements::{is_closure, line_breaks};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{expand_tabs, is_annotation, line_end};
use crate::sniff_options::flag;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts the body of a control structure in braces: "if ($a) b();" to "if ($a) { b(); }".
pub struct InlineControlStructure {
    /// Else the sniff only warns, and ECS drops its warnings.
    pub error: bool,
}

impl Default for InlineControlStructure {
    fn default() -> Self {
        Self { error: true }
    }
}

const KEYWORDS: &[&[u8]] = &[
    b"if", b"else", b"elseif", b"foreach", b"while", b"do", b"for",
];

impl Fixer for InlineControlStructure {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\InlineControlStructureSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/ControlStructures/InlineControlStructureSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            error: flag(options, "error", self.error),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !self.error {
            return false;
        }
        let eol = line_end(s);
        let mut changed = false;
        // nested structures first
        for i in (0..s.len()).rev() {
            if s.is_any_keyword(Some(i), KEYWORDS) && wrap_body(s, i, eol) {
                relex(s);
                changed = true;
            }
        }
        changed
    }
}

fn wrap_body(s: &mut Stream, keyword: usize, eol: &[u8]) -> bool {
    let Some(head_end) = head_end(s, keyword) else {
        return false;
    };
    let Some(first) = s.next_meaningful(head_end) else {
        return false;
    };
    let has_no_body = s.is_any_punct(Some(first), &[b"{", b":", b";"])
        || s.kind(first) == Kind::CloseTag
        || (s.is_keyword(Some(keyword), b"else") && s.is_keyword(Some(first), b"if"));
    if has_no_body {
        return false;
    }
    let Some(end) = body_end(s, first) else {
        return false;
    };

    let (comment, next) = match trailing_comment(s, end) {
        Some(comment) => (Some(comment), s.next_non_whitespace(comment)),
        None => (None, s.next_non_whitespace(end)),
    };
    if comment.is_none() && !s.is_any_punct(Some(end), &[b";", b"}"]) {
        append(s, end, b"; ");
    }
    if let Some(next) = next.filter(|_| s.is_any_keyword(next, &[b"else", b"elseif"])) {
        let v = [b"} ", s.at(next).value.as_slice()].concat();
        s.set_value(next, v);
    } else {
        close_body(s, keyword, end, comment, next.is_some(), eol);
    }
    let has_space = s.kind(head_end + 1) == Kind::Whitespace;
    append(s, head_end, if has_space { b" {" } else { b" { " });
    true
}

fn append(s: &mut Stream, i: usize, v: &[u8]) {
    let v = [&s.at(i).value, v].concat();
    s.set_value(i, v);
}

fn close_body(
    s: &mut Stream,
    keyword: usize,
    end: usize,
    comment: Option<usize>,
    has_next: bool,
    eol: &[u8],
) {
    let (kind, line) = first_on_line(s, keyword);
    let indent = if kind == Kind::Whitespace {
        expand_tabs(&line, 0).0
    } else {
        Vec::new()
    };
    let brace = [indent.as_slice(), b"}"].concat();
    let Some(comment) = comment else {
        let is_in_markup = matches!(kind, Kind::InlineHtml | Kind::OpenTag);
        let before: &[u8] = if is_in_markup { b"" } else { eol };
        append(s, end, &[before, &brace].concat());
        return;
    };
    let is_line_comment = s.at(comment).is_line_comment();
    let adds_break = has_next && is_line_comment && !is_annotation(&s.at(comment).value);
    let after: &[u8] = if adds_break { eol } else { b"" };
    let space = s
        .tokens()
        .get(comment + 1)
        .filter(|t| t.kind == Kind::Whitespace)
        .map(|t| t.value.to_vec());
    match space.and_then(|v| v.iter().position(|&c| c == b'\n').map(|p| (v, p + 1))) {
        Some((v, p)) => {
            s.set_value(comment + 1, [&v[..p], &brace, after, &v[p..]].concat());
        }
        None => append(s, comment, &[eol, &brace].concat()),
    }
}

/// The last token before the body: the ")" of the condition, or the keyword.
fn head_end(s: &Stream, keyword: usize) -> Option<usize> {
    if s.is_any_keyword(Some(keyword), &[b"else", b"do"]) {
        return Some(keyword);
    }
    s.next_meaningful(keyword)
        .filter(|&open| s.is_punct(Some(open), b"("))
        .and_then(|open| s.match_forward(open))
}

/// The last token of the statement from first. None when it has a control
/// structure without braces.
fn body_end(s: &Stream, first: usize) -> Option<usize> {
    let mut last = first;
    let mut i = first;
    while i < s.len() {
        if s.is_punct(Some(i), b";") {
            return Some(i);
        }
        if s.kind(i) == Kind::CloseTag {
            return Some(last);
        }
        let is_expression = is_closure(s, i)
            || s.is_anonymous_class(i)
            || (s.is_keyword(Some(i), b"match") && scope_end(s, i).is_some());
        if is_expression {
            i = scope_end(s, i)?;
        } else if let Some(end) = statement_scope_end(s, i) {
            let next = s.next_meaningful(end);
            let continues = if s.is_any_keyword(Some(i), &[b"if", b"elseif"]) {
                s.is_any_keyword(next, &[b"elseif", b"else"])
            } else {
                s.is_any_keyword(Some(i), &[b"try", b"catch", b"finally"])
                    && s.is_any_keyword(next, &[b"catch", b"finally"])
            };
            if !continues {
                return if s.is_keyword(Some(i), b"do") {
                    s.next_punct(end, &[b";"])
                } else if s.is_punct(Some(end), b"}") {
                    Some(end)
                } else {
                    // "endif;"
                    next.filter(|_| s.is_punct(next, b";")).or(Some(end))
                };
            }
            i = end;
        } else if s.is_any_keyword(Some(i), KEYWORDS) {
            return None;
        } else {
            i = s.match_forward(i).unwrap_or(i);
        }
        if !s.at(i).is_trivia() {
            last = i;
        }
        i += 1;
    }
    Some(last)
}

fn statement_scope_end(s: &Stream, i: usize) -> Option<usize> {
    let has_scope = s.is_any_keyword(Some(i), KEYWORDS)
        || s.is_any_keyword(
            Some(i),
            &[
                b"switch",
                b"try",
                b"catch",
                b"finally",
                b"declare",
                b"function",
                b"class",
            ],
        );
    if has_scope { scope_end(s, i) } else { None }
}

/// The "}" or the "endif", "endwhile", ... of the structure at i.
fn scope_end(s: &Stream, i: usize) -> Option<usize> {
    let mut open = s.next_meaningful(i);
    if s.is_any_keyword(Some(i), &[b"function", b"class"]) {
        while let Some(j) = open.filter(|&j| !s.is_any_punct(Some(j), &[b"{", b";"])) {
            open = s.next_meaningful(s.match_forward(j).unwrap_or(j));
        }
    } else if s.is_punct(open, b"(") {
        open = s.match_forward(open?).and_then(|j| s.next_meaningful(j));
    }
    let open = open?;
    if s.is_punct(Some(open), b"{") {
        return s.match_forward(open);
    }
    if s.is_punct(Some(open), b":") {
        return alternative_end(s, i, open);
    }
    None
}

fn alternative_end(s: &Stream, i: usize, colon: usize) -> Option<usize> {
    let keyword = s.at(i).value.to_ascii_lowercase();
    let start: &[u8] = match keyword.as_slice() {
        b"elseif" | b"else" => b"if",
        other => other,
    };
    let end = [b"end", start].concat();
    let mut depth = 0;
    for j in colon + 1..s.len() {
        if s.is_keyword(Some(j), &end) {
            if depth == 0 {
                return Some(j);
            }
            depth -= 1;
        } else if s.is_keyword(Some(j), start)
            && head_end(s, j).is_some_and(|head| s.is_punct(s.next_meaningful(head), b":"))
        {
            depth += 1;
        }
    }
    None
}

/// The last comment in the line of end, when nothing else is behind end.
fn trailing_comment(s: &Stream, end: usize) -> Option<usize> {
    let next = s.next_meaningful(end);
    if next.is_some_and(|next| line_breaks(s, end + 1, next) == 0) {
        return None;
    }
    let comment = (end + 1..s.len())
        .take_while(|&i| s.at(i).is_trivia() && !s.at(i).has_newline())
        .filter(|&i| s.at(i).is_comment())
        .last()?;
    let goes_on = s.tokens().get(comment + 1).is_some_and(|t| t.is_comment());
    (!goes_on).then_some(comment)
}

/// The kind and the text of the first token on the line of the token at i.
fn first_on_line(s: &Stream, i: usize) -> (Kind, Vec<u8>) {
    for j in (0..i).rev() {
        let t = s.at(j);
        if let Some(p) = t.value.iter().rposition(|&c| c == b'\n') {
            return if p + 1 < t.value.len() {
                (t.kind, t.value[p + 1..].to_vec())
            } else {
                (s.kind(j + 1), s.at(j + 1).value.to_vec())
            };
        }
    }
    (s.kind(0), s.at(0).value.to_vec())
}
