use crate::calls::{punct, relex};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::width;
use crate::sniff_options::{flag, size};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the space around ".": "$a . 'b'" -> "$a.'b'".
#[derive(Clone, Copy, Default)]
pub struct ConcatenationSpacing {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

impl Fixer for ConcatenationSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Strings/ConcatenationSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            spacing: size(options, "spacing", self.spacing),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.spacing > 0 || self.ignore_newlines {
            let mut changed = false;
            for _ in 0..50 {
                if !self.pass(s) {
                    break;
                }
                changed = true;
                relex(s);
            }
            return changed;
        }
        let mut changed = false;
        // from the end, so the indexes before stay valid
        for i in (1..s.len()).rev() {
            // the last token but one is not checked
            if !s.is_punct(Some(i), b".") || i + 2 >= s.len() {
                continue;
            }
            if s.is_phpcs_space(i + 1) {
                s.remove_at(i + 1);
                wrap_number(s, i + 1);
                changed = true;
            }
            let follows_heredoc = s.prev_meaningful(i).is_some_and(|p| s.at(p).ends_heredoc());
            if !follows_heredoc && s.is_phpcs_space(i - 1) {
                if s.drop_phpcs_space(i - 1) && i > 1 {
                    wrap_number(s, i - 2);
                }
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// "1 . 2" would become the number "1.2".
fn wrap_number(s: &mut Stream, i: usize) -> bool {
    let is_number = i < s.len() && s.kind(i) == Kind::Number;
    if is_number {
        s.insert_at(i + 1, punct(b")"));
        s.insert_at(i, punct(b"("));
    }
    is_number
}

/// The space on a side of a ".": its width, None over a line break.
fn side_space(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_phpcs_space(i) {
        return Some(0);
    }
    let has_newline = s.at(i).value.iter().any(|&c| c == b'\r' || c == b'\n');
    (!has_newline).then(|| width(s, i))
}

impl ConcatenationSpacing {
    fn is_fine(&self, space: Option<usize>) -> bool {
        space.map_or(self.ignore_newlines, |n| n == self.spacing)
    }

    /// One run over the file with options other than the default ones.
    fn pass(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            // the last token but one is not checked
            if !s.is_punct(Some(i), b".") || i + 2 >= s.len() {
                i += 1;
                continue;
            }
            let follows_heredoc = s.prev_meaningful(i).is_some_and(|p| s.at(p).ends_heredoc());
            let before = if i > 0 { side_space(s, i - 1) } else { Some(0) };
            let after = side_space(s, i + 1);
            if (follows_heredoc || self.is_fine(before)) && self.is_fine(after) {
                i += 1;
                continue;
            }
            let padding = b" ".repeat(self.spacing);
            // after first, so i stays valid
            if after.is_some() || !self.ignore_newlines {
                changed |= self.set_after(s, i + 1, &padding);
            }
            if !follows_heredoc && (before.is_some() || !self.ignore_newlines) {
                if i > 0 && s.is_phpcs_space(i - 1) {
                    changed = true;
                    if !padding.is_empty() {
                        let keep = s.comment_newline(i - 1);
                        let value = [&s.at(i - 1).value[..keep], &padding[..]].concat();
                        s.set_value(i - 1, value);
                    } else if s.drop_phpcs_space(i - 1) {
                        i -= 1;
                        if i > 0 && wrap_number(s, i - 1) {
                            i += 2;
                        }
                    }
                } else if self.spacing > 0 {
                    s.insert_at(i, Token::new(Kind::Whitespace, &padding));
                    changed = true;
                    i += 1;
                }
            }
            i += 1;
        }
        changed
    }

    fn set_after(&self, s: &mut Stream, i: usize, padding: &[u8]) -> bool {
        if !s.is_phpcs_space(i) {
            if self.spacing > 0 {
                s.insert_at(i, Token::new(Kind::Whitespace, padding));
                return true;
            }
            return false;
        }
        if padding.is_empty() {
            s.remove_at(i);
            wrap_number(s, i);
        } else {
            s.set_value(i, padding.to_vec());
        }
        true
    }
}
