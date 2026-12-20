//! PHP_CodeSniffer's AbstractPatternSniff: compares code with a pattern like
//! "if (...) {EOL" and shows what it found instead.

use crate::phpcs_file::{PhpcsFile, find};
use crate::phpcs_report::{Report, is_unnamed_class};
use crate::phpcs_scope::Code;

pub enum Step {
    Token(Code),
    /// One space.
    Space,
    /// Any name: "abc".
    Name,
    /// A line break: "EOL".
    Break,
    /// All up to the ")".
    Parens,
    /// All up to the "}".
    Braces,
}

pub struct Pattern {
    /// As the message shows it.
    pub text: &'static str,
    /// The step that the token at hand has to match.
    pub start: usize,
    pub steps: &'static [Step],
}

struct Matcher<'a> {
    f: &'a PhpcsFile,
    ignores_comments: bool,
}

/// Reports each token that starts a pattern and does not match one.
pub fn report_mismatches(
    f: &PhpcsFile,
    report: &mut Report,
    patterns: &[Pattern],
    ignores_comments: bool,
) {
    let matcher = Matcher {
        f,
        ignores_comments,
    };
    for i in 0..f.len() {
        let mut first = None;
        for pattern in patterns {
            if !matches!(pattern.steps[pattern.start], Step::Token(code) if matcher.has_code(i, code))
            {
                continue;
            }
            match matcher.compare(pattern, i) {
                None => {}
                Some(None) => break,
                Some(Some(found)) => first = first.or(Some((pattern.text, found))),
            }
        }
        if let Some((expected, found)) = first {
            let found = found.replace("\r\n", "\\n").replace(['\n', '\r'], "\\n");
            let found = found.replace('\t', "\\t").replace("EOL", "\\n");
            let expected = expected.replace("EOL", "\\n");
            let message = format!("Expected \"{expected}\"; found \"{found}\"");
            report.add(i, "Found", message);
        }
    }
}

impl Matcher<'_> {
    fn has_code(&self, i: usize, code: Code) -> bool {
        let f = self.f;
        match code {
            "function" => f.scopes().codes[i] == code && !f.is_closure(i),
            "abstract" => f.is_keyword(i, b"abstract"),
            _ => f.scopes().codes[i] == code,
        }
    }

    fn is_comment(&self, i: usize) -> bool {
        self.f.is_empty(i) && !self.f.is_space(i)
    }

    fn is_ignored(&self, i: usize) -> bool {
        self.f.is_space(i) || self.ignores_comments && self.is_comment(i)
    }

    fn text(&self, tokens: std::ops::Range<usize>) -> String {
        let content: Vec<&[u8]> = tokens.map(|i| self.f.content(i)).collect();
        String::from_utf8_lossy(&content.concat()).into_owned()
    }

    /// The keyword of a bracket that starts behind last.
    fn belongs_to_later(&self, i: usize, last: usize) -> bool {
        let f = self.f;
        let owner = if f.is_any(i, &[b"{", b"}"]) {
            f.scopes().scopes[i].condition
        } else if f.is_any(i, &[b"(", b")"]) {
            self.paren_owner(f.partner(i).map_or(i, |partner| partner.min(i)))
        } else {
            None
        };
        owner.is_some_and(|owner| owner > last)
    }

    fn paren_owner(&self, open: usize) -> Option<usize> {
        const OWNERS: &[&[u8]] = &[
            b"fn", b"eval", b"isset", b"empty", b"unset", b"array", b"list",
        ];
        let f = self.f;
        f.scopes().paren_owner(open).or_else(|| {
            let prev = f.prev_effective(open)?;
            let is_owner = OWNERS
                .iter()
                .any(|word| f.orig(prev).eq_ignore_ascii_case(word));
            (is_owner || is_unnamed_class(f, prev)).then_some(prev)
        })
    }

    /// None when the pattern is for other code, else the text that does not
    /// match it, if any.
    fn compare(&self, pattern: &Pattern, start: usize) -> Option<Option<String>> {
        let f = self.f;
        let (mut found, mut differs) = self.compare_before(pattern, start)?;
        let steps = &pattern.steps[pattern.start..];
        if start + steps.len() > f.len() {
            return None;
        }
        let mut i = start;
        let mut last = None;
        for (n, step) in steps.iter().enumerate() {
            if i >= f.len() {
                break;
            }
            let next_skips = matches!(steps.get(n + 1), Some(Step::Parens | Step::Braces));
            match step {
                Step::Space => {
                    let is_comment = |i: usize| i < f.len() && self.is_comment(i);
                    if self.ignores_comments && (is_comment(i) || is_comment(i + 1)) {
                        continue;
                    }
                    let mut space = String::new();
                    if f.is_space(i) {
                        if n + 1 == steps.len() {
                            space = self.text(i..i + 1);
                        } else {
                            let next = f.next_effective(i).unwrap_or(f.len());
                            space = self.text(i..next);
                            last = Some(i);
                            i = next;
                        }
                        if last != Some(i) {
                            found += &space;
                        }
                    } else if last != Some(i) {
                        found += &self.text(i..i + 1);
                        last = Some(i);
                    }
                    differs |= if next_skips {
                        !space.starts_with(' ')
                    } else {
                        space != " "
                    };
                }
                Step::Token(code) => {
                    let next = f.next(i, |j| !self.is_ignored(j))?;
                    if !self.has_code(next, code)
                        || last.is_some_and(|last| self.belongs_to_later(next, last))
                    {
                        return None;
                    }
                    if next > i {
                        found += &self.text(i..next);
                        let has_comment = (i..next).any(|j| self.is_comment(j));
                        differs |= !self.ignores_comments || !has_comment;
                        differs |= f.line(next) != f.line(i);
                    }
                    if last != Some(next) {
                        found += &self.text(next..next + 1);
                        last = Some(next);
                    }
                    i = if next_skips { next } else { next + 1 };
                }
                Step::Parens | Step::Braces => {
                    let open = f.prev(i + 1, |j| {
                        f.is_any(j, &[b"{", b"("]) || f.is(j, b"[") && !f.is_short_array(j)
                    })?;
                    if matches!(step, Step::Parens) {
                        i = f.closer(open).filter(|_| f.is(open, b"("))? + 1;
                        found += "...)";
                    } else {
                        let close = f.scopes().scopes[open].closer;
                        i = close.filter(|_| f.is(open, b"{"))? + 1;
                        found += "...}";
                    }
                }
                Step::Name => {
                    differs |= f.scopes().codes[i] != "string";
                    if last != Some(i) {
                        found += "abc";
                        last = Some(i);
                    }
                    i += 1;
                }
                Step::Break => {
                    let end = f.next(i, |j| find(f.content(j), f.eol).is_some());
                    let next = if let Some(end) = end {
                        differs |= !self.ignores_comments && self.is_comment(end);
                        match f.next(i, |j| !self.is_ignored(j)) {
                            _ if end == i => i + 1,
                            Some(next) if next >= end => end + 1,
                            next => {
                                differs = true;
                                next.unwrap_or(i)
                            }
                        }
                    } else {
                        differs = true;
                        f.len() - 1
                    };
                    if last != Some(i) {
                        found += &self.text(i..next.max(i));
                        last = next.checked_sub(1);
                    }
                    i = next;
                }
            }
        }
        Some(differs.then_some(found))
    }

    /// The steps before the start: one token and a space.
    fn compare_before(&self, pattern: &Pattern, start: usize) -> Option<(String, bool)> {
        let f = self.f;
        let [Step::Token(code), ..] = pattern.steps[..pattern.start] else {
            return Some((String::new(), false));
        };
        let end = start.checked_sub(1)?;
        let space = if f.is_space(end) {
            self.text(end..start)
        } else {
            String::new()
        };
        let differs = f.content(end) != b" ";
        let prev = f.prev(start, |j| !self.is_ignored(j))?;
        if !self.has_code(prev, code) {
            return None;
        }
        Some((self.text(prev..end.max(prev + 1)) + &space, differs))
    }
}
