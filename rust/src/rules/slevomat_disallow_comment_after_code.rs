use super::slevomat_long_type_hints::{column, expand_tabs};
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::string_end;
use crate::phpcs::{line_end, spaces_to_tabs};
use crate::signatures::is_closure;
use crate::stream::Stream;
use crate::token::Kind;

/// Moves a comment after code to a line before it: "foo(); // bar".
pub struct DisallowCommentAfterCode;

impl Fixer for DisallowCommentAfterCode {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\DisallowCommentAfterCodeSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/DisallowCommentAfterCodeSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // a line can have several comments after its code
        while move_comments(s) {
            relex(s);
            changed = true;
        }
        changed
    }
}

/// Where a line starts: the last token with a line break before it, and the
/// position after that. The first line has no such token.
#[derive(Clone, Copy)]
struct Line {
    token: Option<usize>,
    at: usize,
}

impl Line {
    fn of(s: &Stream, i: usize) -> Self {
        for j in (0..i).rev() {
            if let Some(p) = s.at(j).value.iter().rposition(|&c| c == b'\n') {
                return Line {
                    token: Some(j),
                    at: p + 1,
                };
            }
        }
        Line { token: None, at: 0 }
    }

    /// The first token that starts in the line.
    fn next(self) -> usize {
        self.token.map_or(0, |token| token + 1)
    }

    fn rest(self, s: &Stream) -> &[u8] {
        self.token
            .map_or(b"", |token| &s.at(token).value[self.at..])
    }

    fn starts_in(self, s: &Stream, kind: Kind) -> bool {
        self.token
            .is_some_and(|token| s.kind(token) == kind && !self.rest(s).is_empty())
    }

    /// The whitespace that the line starts with, without tabs.
    fn indent(self, s: &Stream) -> Vec<u8> {
        let mut indent = match self.token {
            Some(token) if s.kind(token) == Kind::Whitespace => self.rest(s).to_vec(),
            _ => Vec::new(),
        };
        let next = self.next();
        if next < s.len() && s.kind(next) == Kind::Whitespace {
            indent.extend_from_slice(&s.at(next).value);
        }
        expand_tabs(&indent, 0, b"\n")
    }
}

/// What to do once the new places of all comments are known.
#[derive(Default)]
struct Edits {
    /// Tokens and the text to add after them.
    added: Vec<(usize, Vec<u8>)>,
    /// Tokens, positions in them and the text to insert there.
    inserted: Vec<(usize, usize, Vec<u8>)>,
    /// Tokens and what their text then starts at.
    cut: Vec<(usize, usize)>,
    cleared: Vec<usize>,
}

impl Edits {
    fn apply(mut self, s: &mut Stream) {
        for (token, text) in &self.added {
            let v = [s.at(*token).value.as_slice(), text].concat();
            s.set_value(*token, v);
        }
        self.inserted.sort_by_key(|&(token, at, _)| (token, at));
        for (token, at, text) in self.inserted.iter().rev() {
            let v = &s.at(*token).value;
            let v = [&v[..*at], text, &v[*at..]].concat();
            s.set_value(*token, v);
        }
        for &(token, start) in &self.cut {
            let v = s.at(token).value[start..].to_vec();
            s.set_value(token, v);
        }
        for &token in &self.cleared {
            s.clear(token);
        }
    }
}

fn move_comments(s: &mut Stream) -> bool {
    let eol = line_end(s);
    let mut literals = None;
    let mut edits = Edits::default();
    for i in 1..s.len() {
        if !s.at(i).is_comment() || s.at(i - 1).is_comment() || is_of_anonymous_class(s, i) {
            continue;
        }
        let line = Line::of(s, i);
        let is_first = line.rest(s).trim_ascii().is_empty()
            && (line.next()..i).all(|j| s.kind(j) == Kind::Whitespace);
        if is_first {
            continue;
        }
        let Some((end, rest)) = end_of_comment(s, i) else {
            continue;
        };
        let literals = literals.get_or_insert_with(|| literals_of(s));
        move_comment(s, &mut edits, literals, i, (end, rest), eol);
    }
    let changed = !edits.added.is_empty();
    edits.apply(s);
    changed
}

/// "new /** @internal */ class": other rules would add the comment again.
fn is_of_anonymous_class(s: &Stream, i: usize) -> bool {
    s.is_keyword(s.prev_meaningful(i), b"new")
        && s.next_meaningful(i).is_some_and(|next| {
            s.is_any_keyword(Some(next), &[b"class", b"readonly"])
                || s.kind(next) == Kind::AttributeStart
        })
}

/// The last token of the comment, and where the next line starts in the token
/// after it. None when code follows.
fn end_of_comment(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let mut end = i;
    while end + 1 < s.len() && s.at(end + 1).is_comment() {
        end += 1;
    }
    if end + 1 == s.len() {
        return Some((end, 0));
    }
    if s.kind(end + 1) != Kind::Whitespace {
        return None;
    }
    let v = &s.at(end + 1).value;
    match v.iter().position(|&c| c == b'\n') {
        Some(p) => Some((end, p + 1)),
        None => (end + 2 == s.len()).then_some((end, v.len())),
    }
}

/// The first and the last token of each string and heredoc.
fn literals_of(s: &Stream) -> Vec<(usize, usize)> {
    let mut literals = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let end = string_end(s, i).or_else(|| (s.kind(i) == Kind::String).then_some(i));
        if let Some(end) = end {
            literals.push((i, end));
            i = end;
        }
        i += 1;
    }
    literals
}

fn move_comment(
    s: &Stream,
    edits: &mut Edits,
    literals: &[(usize, usize)],
    i: usize,
    (end, rest): (usize, usize),
    eol: &[u8],
) {
    if literals.iter().any(|&(start, end)| start < i && i < end) {
        return;
    }
    let line = Line::of(s, i);
    let (Some(target), Some(before)) =
        (statement_line(s, literals, line), s.prev_non_whitespace(i))
    else {
        return;
    };
    let mut comment = Vec::new();
    for j in i..=end {
        comment.extend_from_slice(&s.at(j).value);
    }
    if s.at(end).is_line_comment() && rest > 0 {
        comment.extend_from_slice(&s.at(end + 1).value[..rest]);
    }
    let mut comment = expand_tabs(&comment, column(s, i), eol);
    if !comment.ends_with(eol) {
        comment.extend_from_slice(eol);
    }
    let indent = line.indent(s);
    let first = first_token(s, line);
    if opens_else_or_closure(s, before) {
        let text = [eol, &indent, b"    ", &comment].concat();
        edits.added.push((before, spaces_to_tabs(&text)));
    } else if s.is_punct(Some(first), b"}") && !line.starts_in(s, Kind::String) {
        let text = [eol, &indent, &comment].concat();
        edits.added.push((before, spaces_to_tabs(&text)));
    } else if let Some(token) = target.token {
        let text = spaces_to_tabs(&[target.indent(s), comment].concat());
        edits.inserted.push((token, target.at, text));
        edits.added.push((before, eol.to_vec()));
    } else {
        return;
    }
    if rest > 0 {
        edits.cut.push((end + 1, rest));
    }
    edits.cleared.extend(before + 1..=end);
}

fn first_token(s: &Stream, line: Line) -> usize {
    let next = line.next();
    match s.kind(next) {
        Kind::Whitespace => next + 1,
        _ => next,
    }
}

/// The line itself or, when it starts in a string, the one where the code
/// before that starts. None when a comment there would be in other text.
fn statement_line(s: &Stream, literals: &[(usize, usize)], mut line: Line) -> Option<Line> {
    loop {
        let next = line.next();
        let literal = literals.iter().find(|&&(start, end)| {
            let is_open = line.token.is_some_and(|token| start <= token) && next <= end
                || Some(end) == line.token && !line.rest(s).is_empty();
            is_open || start == next && line.rest(s).is_empty() && !s.at(start).starts_heredoc()
        });
        let Some(&(start, _)) = literal else {
            break;
        };
        let mut before = s.prev_non_whitespace(start)?;
        while let Some(&(start, _)) = literals.iter().find(|&&(_, end)| end == before) {
            before = s.prev_non_whitespace(start)?;
        }
        line = Line::of(s, before);
        // the token itself can have the line break
        if before == line.next() && line.token.is_none() {
            break;
        }
    }
    let is_text = [Kind::Comment, Kind::DocComment, Kind::InlineHtml]
        .iter()
        .any(|&kind| line.starts_in(s, kind));
    let first = s.kind(first_token(s, line));
    let is_tag = matches!(first, Kind::OpenTag | Kind::CloseTag | Kind::InlineHtml);
    (!is_text && !is_tag).then_some(line)
}

/// The "{" of an else, elseif or closure.
fn opens_else_or_closure(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{")
        && s.match_forward(i).is_some()
        && s.brace_owner(i).is_some_and(|owner| {
            s.is_any_keyword(Some(owner), &[b"else", b"elseif"])
                || s.is_keyword(Some(owner), b"function") && is_closure(s, owner)
        })
}
