use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::sniff_options::{flag, size};
use crate::stream::Stream;
use crate::token::Kind;

/// Spaces the head of a for loop: "for ( $i = 0;$i < 1 ; $i++ )" to "for ($i = 0; $i < 1; $i++)".
#[derive(Clone, Copy, Default)]
pub struct ForLoopDeclaration {
    pub required_spaces_after_open: usize,
    pub required_spaces_before_close: usize,
    pub ignore_newlines: bool,
}

impl Fixer for ForLoopDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ForLoopDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            required_spaces_after_open: size(
                options,
                "requiredSpacesAfterOpen",
                self.required_spaces_after_open,
            ),
            required_spaces_before_close: size(
                options,
                "requiredSpacesBeforeClose",
                self.required_spaces_before_close,
            ),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.required_spaces_after_open > 0
            || self.required_spaces_before_close > 0
            || self.ignore_newlines
        {
            return fix_tokens(s, |f, i| f.is_keyword(i, b"for"), |f, i| self.process(f, i));
        }
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.is_keyword(Some(i), b"for") {
                changed |= space_head(s, i);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn space_head(s: &mut Stream, keyword: usize) -> bool {
    let Some(open) = s.next_punct(keyword, &[b"("]) else {
        return false;
    };
    let Some(mut close) = s.match_forward(open) else {
        return false;
    };
    let semicolons = semicolons(s, open, close);
    let mut changed = false;

    // a line comment before the ")" needs its line break
    if s.kind(close - 1) == Kind::Whitespace && !ends_with_line_comment(s, close) {
        s.remove_at(close - 1);
        close -= 1;
        changed = true;
    }
    for (n, &semicolon) in semicolons.iter().enumerate().rev() {
        // the space before the ")" is gone by now
        let next = s.next_non_whitespace(semicolon).unwrap_or(close);
        let is_last_part = n == 1 && next == close;
        if !is_last_part && !s.is_punct(Some(next), b";") {
            changed |= put_one_space_after(s, semicolon);
        }
        if s.is_phpcs_space(semicolon - 1) {
            s.drop_phpcs_space(semicolon - 1);
            changed = true;
        }
    }
    if s.kind(open + 1) == Kind::Whitespace {
        s.remove_at(open + 1);
        changed = true;
    }
    changed
}

/// The two semicolons between the parts, not those in a closure.
fn semicolons(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = open + 1;
    while i < close && out.len() < 2 {
        if s.is_punct(Some(i), b";") {
            out.push(i);
        } else if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    out
}

fn ends_with_line_comment(s: &Stream, close: usize) -> bool {
    s.prev_non_whitespace(close)
        .is_some_and(|p| s.at(p).is_comment())
        && s.at(close - 1).has_newline()
}

fn put_one_space_after(s: &mut Stream, i: usize) -> bool {
    let is_space = s.kind(i + 1) == Kind::Whitespace;
    if is_space && !s.at(i + 1).has_newline() && s.phpcs_width(i + 1) == 1 {
        return false;
    }
    set_space_after(s, i, b" ")
}

impl ForLoopDeclaration {
    /// The sniff itself, for options other than the default ones.
    fn process(&self, f: &PhpcsFixer, i: usize) {
        let Some(open) = f.next(i, |j| f.is(j, b"(")) else {
            return;
        };
        let Some(close) = f.closer(open) else {
            return;
        };
        // PHP_CodeSniffer finds nothing and reads that as the first token
        let after = |from: usize, end: usize| (from..end).find(|&j| !f.is_space(j)).unwrap_or(0);
        let before =
            |from: usize, end: usize| (end..=from).rev().find(|&j| !f.is_space(j)).unwrap_or(0);
        let pad = |n: usize| b" ".repeat(n);
        let (wanted_after, wanted_before) = (
            self.required_spaces_after_open,
            self.required_spaces_before_close,
        );

        if wanted_after == 0 && f.is_space(open + 1) {
            let next = after(open + 1, close);
            if !self.ignore_newlines || f.line(next) == f.line(open) {
                f.changeset(|| {
                    (open + 1..close)
                        .take_while(|&j| f.is_space(j))
                        .for_each(|j| f.clear(j));
                });
            }
        } else if wanted_after > 0 {
            let next = after(open + 1, close);
            let is_newline = f.line(open) != f.line(next);
            let found = if !is_newline && f.is_space(open + 1) {
                f.length(open + 1)
            } else {
                0
            };
            if (is_newline || found != wanted_after) && (!is_newline || !self.ignore_newlines) {
                if !is_newline && found == 0 {
                    f.add(open, &pad(wanted_after));
                } else {
                    f.changeset(|| {
                        f.replace(open + 1, pad(wanted_after));
                        (open + 2..next).for_each(|j| f.clear(j));
                    });
                }
            }
        }

        let prev = before(close - 1, open);
        let is_fixable = f.line(prev) == f.line(close) || !f.is_empty(prev);
        if wanted_before == 0
            && f.is_space(close - 1)
            && (!self.ignore_newlines || f.line(prev) == f.line(close))
        {
            if is_fixable {
                f.changeset(|| {
                    (open + 1..close)
                        .rev()
                        .take_while(|&j| f.is_space(j))
                        .for_each(|j| f.clear(j));
                });
            }
        } else if wanted_before > 0 {
            let is_newline = f.line(close) != f.line(prev);
            let found = if !is_newline && f.is_space(close - 1) {
                f.length(close - 1)
            } else {
                0
            };
            if (is_newline || found != wanted_before)
                && (!is_newline || !self.ignore_newlines)
                && is_fixable
            {
                if !is_newline && found == 0 {
                    f.add_before(close, &pad(wanted_before));
                } else {
                    f.changeset(|| {
                        f.replace(close - 1, pad(wanted_before));
                        (prev + 1..close - 1).for_each(|j| f.clear(j));
                    });
                }
            }
        }

        let mut count = 0;
        let mut semicolon = open;
        while count < 2 {
            let Some(found) = (semicolon + 1..close).find(|&j| f.is(j, b";")) else {
                return;
            };
            semicolon = found;
            if f.enclosing_scope(semicolon)
                .is_some_and(|scope| scope > open)
            {
                continue;
            }
            count += 1;
            let prev = before(semicolon - 1, open);
            if (count != 1 || prev != open) && f.is_space(semicolon - 1) {
                f.changeset(|| (prev + 1..semicolon).for_each(|j| f.clear(j)));
            }
            let next = after(semicolon + 1, close + 1);
            if count == 2 && next == close {
                continue;
            }
            if !f.is_space(semicolon + 1) && !f.is(semicolon + 1, b";") {
                f.add(semicolon, b" ");
            } else if f.is_space(semicolon + 1) && !f.is(next, b";") {
                let is_newline = f.line(semicolon) != f.line(next);
                if (is_newline || f.length(semicolon + 1) != 1)
                    && (!is_newline || !self.ignore_newlines)
                {
                    f.changeset(|| {
                        f.replace(semicolon + 1, b" ");
                        (semicolon + 2..next).for_each(|j| f.clear(j));
                    });
                }
            }
        }
    }
}
