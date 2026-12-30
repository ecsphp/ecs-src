use super::no_superfluous_elseif::is_exit;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::tagged_comments::skip_space;
use crate::token::{Kind, Token};

/// Marks a case that falls through to the next one with "// no break", or the
/// configured text.
#[derive(Clone)]
pub struct NoBreakComment {
    pub comment_text: Vec<u8>,
}

impl Default for NoBreakComment {
    fn default() -> Self {
        NoBreakComment {
            comment_text: b"no break".to_vec(),
        }
    }
}

impl Fixer for NoBreakComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoBreakCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        let text = options.get("comment_text").and_then(Value::as_str);
        if let Some(text) = text.filter(|text| !text.contains(['\r', '\n'])) {
            let text = if text.is_empty() { "no break" } else { text };
            f.comment_text = text.as_bytes().to_vec();
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"switch")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !(0..s.len()).any(|i| s.is_keyword(Some(i), b"switch")) {
            return false;
        }
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let is_case = if s.is_keyword(Some(i), b"default") {
                !s.is_punct(s.next_meaningful(i), b"=>") // not of a match
            } else {
                s.is_keyword(Some(i), b"case") && !is_enum_case(s, i)
            };
            if is_case && let Some(colon) = s.next_punct(i, &[b":", b";"]) {
                changed |= fix_case(s, colon, &self.comment_text);
            }
        }
        changed
    }
}

fn fix_case(s: &mut Stream, colon: usize, text: &[u8]) -> bool {
    let (mut is_empty, mut falls_through) = (true, true);
    let mut comment = None;
    let mut i = colon;
    while i + 1 < s.len() {
        i += 1;
        let t = s.at(i);
        if is_exit(s, i) {
            falls_through = false;
            continue;
        }
        if t.kind == Kind::Keyword {
            match t.value.to_ascii_lowercase().as_slice() {
                b"for" | b"foreach" | b"while" | b"if" | b"elseif" | b"switch" | b"function"
                | b"match" | b"else" | b"do" | b"class" => {
                    is_empty = false;
                    let Some(end) = structure_end(s, i) else {
                        return false;
                    };
                    i = end;
                    continue;
                }
                b"break" | b"continue" | b"return" | b"goto" => {
                    falls_through = false;
                    continue;
                }
                b"throw" => {
                    let starts_statement = s.prev_meaningful(i).is_some_and(|p| {
                        p == colon
                            || s.kind(p) == Kind::OpenTag
                            || s.is_any_punct(Some(p), &[b"{", b";", b"}"])
                    });
                    falls_through &= !starts_statement;
                    continue;
                }
                b"endswitch" => return remove_comment(s, comment),
                b"case" | b"default" if is_empty || !falls_through => {
                    return remove_comment(s, comment);
                }
                b"case" | b"default" => return mark(s, i, comment, text),
                _ => {}
            }
        }
        if s.is_punct(Some(i), b"}") {
            return remove_comment(s, comment);
        }
        if t.is_comment() {
            if is_no_break(&t.value, text) {
                comment = Some(i);
            }
            // a docblock counts as code
            is_empty &= t.kind == Kind::Comment || comment == Some(i);
        } else if t.kind != Kind::Whitespace {
            is_empty = false;
        }
    }
    false
}

/// Puts the comment on its own line before the next case.
fn mark(s: &mut Stream, mut case: usize, comment: Option<usize>, text: &[u8]) -> bool {
    if let Some(comment) = comment {
        if s.prev_non_whitespace(case) == Some(comment) {
            let had_line = s.at(comment - 1).has_newline();
            ensure_new_line(s, comment);
            return !had_line;
        }
        let len = s.len();
        remove_comment(s, Some(comment));
        case -= len - s.len();
    }
    let mut at = ensure_new_line(s, case);
    let space = s.at(at).value.to_vec();
    let last = space.iter().rposition(|&c| c == b'\n').unwrap_or(0);
    if space[..last].contains(&b'\n') {
        // the blank lines stay above the comment
        let indent = s.detect_indent(at - 1);
        s.set_value(at, [&space[..last], b"\n", &indent].concat());
        at += 1;
        s.insert_at(at, Token::new(Kind::Whitespace, &space[last..]));
    }
    s.insert_at(at, Token::new(Kind::Comment, [b"// ", text].concat()));
    ensure_new_line(s, at);
    true
}

/// Starts a line at i; returns the space before it.
fn ensure_new_line(s: &mut Stream, i: usize) -> usize {
    let line = [b"\n", &s.detect_indent(i)[..]].concat();
    if s.kind(i - 1) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, line));
        return i;
    }
    if !s.at(i - 1).has_newline() {
        s.set_value(i - 1, line);
    }
    i - 1
}

/// Removes the comment with the line break before it.
fn remove_comment(s: &mut Stream, comment: Option<usize>) -> bool {
    let Some(mut comment) = comment else {
        return false;
    };
    let is_break = |c: &u8| matches!(c, b'\n' | b'\r');
    let is_blank = |c: &u8| matches!(c, b' ' | b'\t');
    let before = s.prev_non_whitespace(comment);
    let is_first = before.is_some_and(|p| s.kind(p) == Kind::OpenTag);
    let space = if is_first { comment + 1 } else { comment - 1 };
    if space < s.len() && s.kind(space) == Kind::Whitespace {
        let v = &s.at(space).value;
        let kept = if is_first {
            let breaks = v.iter().take_while(|c| is_break(c)).count();
            let blanks = v[breaks..].iter().take_while(|c| is_blank(c)).count();
            &v[if breaks > 0 { breaks + blanks } else { 0 }..]
        } else {
            let line = v.iter().rposition(|c| !is_blank(c)).map_or(0, |p| p + 1);
            let end = v[..line].iter().rposition(|c| !is_break(c));
            let end = end.map_or(0, |p| p + 1);
            &v[..if end < line { end } else { v.len() }]
        };
        if kept.is_empty() {
            s.remove_at(space);
            if space < comment {
                comment -= 1;
            }
        } else {
            let kept = kept.to_vec();
            s.set_value(space, kept);
        }
    }
    s.remove_at(comment);
    true
}

/// The last token of the control structure, function or class at i, whose
/// keywords do not belong to the case.
fn structure_end(s: &Stream, i: usize) -> Option<usize> {
    let is_class = s.is_keyword(Some(i), b"class");
    let has_parens = if is_class {
        s.is_punct(s.next_meaningful(i), b"(")
    } else {
        !s.is_any_keyword(Some(i), &[b"else", b"do"])
    };
    let mut at = i;
    if has_parens && let Some(open) = s.next_punct(i, &[b"("]) {
        at = s.match_forward(open)?;
    }
    let body = if s.is_keyword(Some(i), b"function") {
        s.next_punct(at, &[b"{"])?
    } else {
        s.next_meaningful(at)?
    };
    if !s.is_punct(Some(body), b"{") {
        return s.next_punct(body, &[b";"]);
    }
    let close = s.match_forward(body)?;
    if !s.is_keyword(Some(i), b"do") {
        return Some(close);
    }
    let open = s.next_punct(close, &[b"("])?;
    s.next_punct(s.match_forward(open)?, &[b";"])
}

fn is_enum_case(s: &Stream, case: usize) -> bool {
    let mut before = case;
    while let Some(i) = (0..before)
        .rev()
        .find(|&j| s.is_punct(Some(j), b"}") || s.is_any_keyword(Some(j), &[b"enum", b"switch"]))
    {
        if !s.is_punct(Some(i), b"}") {
            return s.is_keyword(Some(i), b"enum");
        }
        let Some(open) = s.match_backward(i) else {
            return false;
        };
        before = open;
    }
    false
}

/// "// no break ..." or "/* no break ... */", with the text for "no break".
fn is_no_break(comment: &[u8], no_break: &[u8]) -> bool {
    let after_text = |at: usize| {
        let start = skip_space(comment, at).unwrap_or(at);
        let end = start + no_break.len();
        let text = comment.get(start..end)?;
        text.eq_ignore_ascii_case(no_break).then_some(end)
    };
    if comment.starts_with(b"#") {
        return after_text(1).is_some();
    }
    if comment.starts_with(b"//") && after_text(2).is_some() {
        return true;
    }
    (0..comment.len()).any(|i| {
        comment[i..].starts_with(b"/*") && {
            let stars = usize::from(comment.get(i + 2) == Some(&b'*'));
            after_text(i + 2 + stars).is_some_and(|end| {
                let rest = &comment[end..];
                rest == b"*/" || (rest.ends_with(b"*/") && skip_space(rest, 0).is_some())
            })
        }
    })
}
