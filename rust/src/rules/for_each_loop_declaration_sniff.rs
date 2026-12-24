use crate::calls::{relex, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::sniff_options::size;
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::Kind;

/// Spaces the head of a foreach: "foreach ( $a AS $k=>$v )" -> "foreach ($a as $k => $v)".
#[derive(Clone, Copy, Default)]
pub struct ForEachLoopDeclarationSniff {
    pub required_spaces_after_open: usize,
    pub required_spaces_before_close: usize,
}

impl Fixer for ForEachLoopDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForEachLoopDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ForEachLoopDeclarationSniff.php"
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
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.required_spaces_after_open > 0 || self.required_spaces_before_close > 0 {
            return fix_tokens(
                s,
                |f, i| f.is_keyword(i, b"foreach"),
                |f, i| self.process(f, i),
            );
        }
        with_joined_space(s, |s| {
            if !(0..s.len()).any(|i| s.is_keyword(Some(i), b"foreach")) {
                return false;
            }

            let mut changed = false;
            for i in (0..s.len()).rev() {
                if s.is_keyword(Some(i), b"foreach") {
                    changed |= fix_head(s, i);
                }
            }
            if changed {
                relex(s);
            }
            changed
        })
    }
}

/// Goes from the end, so the indexes before a change stay valid.
fn fix_head(s: &mut Stream, i: usize) -> bool {
    let Some(open) = s.next_punct(i, &[b"("]) else {
        return false;
    };
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let Some(word) = (open..close).find(|&j| s.is_keyword(Some(j), b"as")) else {
        return false;
    };
    let mut changed = false;
    if close > open + 1 && s.is_phpcs_space(close - 1) {
        s.drop_phpcs_space(close - 1);
        changed = true;
    }
    if let Some(arrow) = (word..close.min(s.len())).find(|&j| s.is_punct(Some(j), b"=>")) {
        changed |= space_after(s, arrow);
        changed |= space_before(s, arrow);
    }
    changed |= space_after(s, word);
    if s.at(word).value != b"as" {
        s.set_value(word, b"as");
        changed = true;
    }
    changed |= space_before(s, word);
    if s.kind(open + 1) == Kind::Whitespace {
        s.remove_at(open + 1);
        changed = true;
    }
    changed
}

/// Only the last line of the whitespace before the token counts.
fn space_before(s: &mut Stream, i: usize) -> bool {
    if !s.is_phpcs_space(i - 1) {
        s.insert_at(i, space());
        return true;
    }
    let v = &s.at(i - 1).value;
    let line = match v.strip_suffix(b"\n") {
        // nothing is on the last line, so this takes its line break
        Some(head) => head
            .strip_suffix(b"\r")
            .unwrap_or(head)
            .iter()
            .rposition(|&c| c == b'\n')
            .map_or(0, |newline| newline + 1),
        None => v.iter().rposition(|&c| c == b'\n').map_or(0, |at| at + 1),
    };
    if &v[line..] == b" " {
        return false;
    }
    let fixed = [&v[..line], b" "].concat();
    s.set_value(i - 1, fixed);
    true
}

/// Only the first line of the whitespace after the token counts, and one space
/// at its end is enough.
fn space_after(s: &mut Stream, i: usize) -> bool {
    if s.kind(i + 1) != Kind::Whitespace {
        s.insert_at(i + 1, space());
        return true;
    }
    let mut v = s.at(i + 1).value.to_vec();
    loop {
        let line = v
            .iter()
            .position(|&c| c == b'\n')
            .map_or(v.len(), |at| at + 1);
        if v[..line].trim_ascii_end().is_empty() && matches!(&v[..line], b" " | b" \n" | b" \r\n") {
            break;
        }
        v.splice(..line, *b" ");
    }
    let changed = v != s.at(i + 1).value;
    s.set_value(i + 1, v);
    changed
}

impl ForEachLoopDeclarationSniff {
    /// The sniff itself, for options other than the default ones.
    fn process(&self, f: &PhpcsFixer, i: usize) {
        let Some(open) = f.next(i, |j| f.is(j, b"(")) else {
            return;
        };
        let Some(close) = f.closer(open) else {
            return;
        };
        let pad = |n: usize| b" ".repeat(n);
        match required_spaces(f, open + 1, self.required_spaces_after_open) {
            Some(n) => f.add(open, &pad(n)),
            None => {}
        }
        match required_spaces(f, close - 1, self.required_spaces_before_close) {
            Some(n) => f.add_before(close, &pad(n)),
            None => {}
        }
        let Some(word) = f.next(open, |j| f.is_keyword(j, b"as")) else {
            return;
        };
        let lower = f.orig(word).to_ascii_lowercase();
        if f.orig(word) != lower {
            f.replace(word, lower);
        }
        if let Some(arrow) = (word..close).find(|&j| f.is(j, b"=>")) {
            if one_space(f, arrow - 1) {
                f.add_before(arrow, b" ");
            }
            if one_space(f, arrow + 1) {
                f.add(arrow, b" ");
            }
        }
        if one_space(f, word - 1) {
            f.add_before(word, b" ");
        }
        if one_space(f, word + 1) {
            f.add(word, b" ");
        }
    }
}

/// Wants n spaces in the whitespace at i. Returns how many to add when there
/// is none.
fn required_spaces(f: &PhpcsFixer, i: usize, n: usize) -> Option<usize> {
    let is_space = f.is_space(i);
    if n == 0 {
        if is_space {
            f.clear(i);
        }
        return None;
    }
    let found = if is_space { f.length(i) } else { 0 };
    if found == n {
        return None;
    }
    if found == 0 {
        return Some(n);
    }
    f.replace(i, b" ".repeat(n));
    None
}

/// Wants one space in the whitespace at i. Returns whether there is none.
fn one_space(f: &PhpcsFixer, i: usize) -> bool {
    if !f.is_space(i) {
        return true;
    }
    if f.length(i) != 1 {
        f.replace(i, b" ");
    }
    false
}
