use crate::fixer::{Fixer, SOURCE_BASE};
use crate::lexer::parse_integer;
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces a "continue" that targets a switch with "break".
pub struct SwitchContinueToBreak;

impl Fixer for SwitchContinueToBreak {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\SwitchContinueToBreakFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/SwitchContinueToBreakFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        x.has_word(b"continue") && x.has_word(b"switch")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s
            .tokens()
            .iter()
            .any(|t| t.kind == Kind::Keyword && t.value.eq_ignore_ascii_case(b"switch"))
        {
            return false;
        }
        let mut search = Search {
            s,
            switch_levels: Vec::new(),
            found: Vec::new(),
        };
        let mut i = 1;
        while i < search.s.len() {
            i = search.visit(i, 0, false) + 1;
        }
        let found = search.found;
        for &i in &found {
            s.set_value(i, b"break");
        }
        !found.is_empty()
    }
}

/// Like SwitchContinueToBreakFixer::doFix(): each visit returns the last token
/// it has looked at.
struct Search<'a> {
    s: &'a Stream,
    switch_levels: Vec<i64>,
    /// Each "continue" that acts like "break".
    found: Vec<usize>,
}

impl Search<'_> {
    fn visit(&mut self, i: usize, depth: i64, is_in_switch: bool) -> usize {
        let s = self.s;
        let at = Some(i);
        if s.is_any_keyword(at, &[b"foreach", b"for", b"while"]) {
            let end = s
                .next_punct(i, &[b"("])
                .and_then(|open| s.match_forward(open))
                .unwrap_or(i);
            let body = (end..s.len())
                .find(|&j| s.is_any_punct(Some(j), &[b"{", b";"]) || s.kind(j) == Kind::CloseTag);
            return match body {
                Some(open) if s.is_punct(body, b"{") => self.visit_loop(open, depth + 1),
                Some(end) => end,
                None => i,
            };
        }
        if s.is_keyword(at, b"do") {
            return match s.next_punct(i, &[b"{"]) {
                Some(open) => self.visit_loop(open, depth + 1),
                None => i,
            };
        }
        if s.is_keyword(at, b"switch") {
            return self.visit_switch(i, depth + 1);
        }
        if s.is_keyword(at, b"continue") {
            return self.visit_continue(i, depth, is_in_switch);
        }
        i
    }

    fn visit_loop(&mut self, open: usize, depth: i64) -> usize {
        let Some(close) = self.s.match_forward(open) else {
            return open;
        };
        let mut i = open + 1;
        while i < close {
            i = self.visit(i, depth, false) + 1;
        }
        close.max(i - 1)
    }

    fn visit_switch(&mut self, i: usize, depth: i64) -> usize {
        let body = self.s.next_punct(i, &[b"{"]);
        let Some((open, close)) = body.and_then(|open| Some((open, self.s.match_forward(open)?)))
        else {
            return i;
        };
        self.switch_levels.push(depth);
        let mut i = open + 1;
        while i < close {
            i = self.visit(i, depth, true) + 1;
        }
        self.switch_levels.pop();
        close
    }

    fn visit_continue(&mut self, i: usize, depth: i64, is_in_switch: bool) -> usize {
        let s = self.s;
        let Some(next) = s.next_meaningful(i) else {
            return i;
        };
        if s.is_punct(Some(next), b";") {
            if is_in_switch {
                self.found.push(i);
            }
            return next;
        }
        if s.kind(next) != Kind::Number {
            return next;
        }
        let Some(after) = s.next_meaningful(next) else {
            return next;
        };
        if let Some(level) = parse_integer(&s.at(next).value)
            && s.is_punct(Some(after), b";")
            && ((is_in_switch && level <= 1) || self.switch_levels.contains(&(depth - level + 1)))
        {
            self.found.push(i);
        }
        after
    }
}
