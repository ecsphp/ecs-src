use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

/// The spaces on one side of an offset bracket.
#[derive(Clone, Copy, PartialEq)]
pub enum OffsetSpacing {
    None,
    Single,
    Ignore,
}

/// Fixes the spaces before and just inside an offset: "$a [ 0 ]" -> "$a[0]", or
/// with "single" to "$a [ 0 ]".
#[derive(Clone, Copy)]
pub struct SpacesAroundOffset {
    pub inside: OffsetSpacing,
    pub outside: OffsetSpacing,
}

impl Default for SpacesAroundOffset {
    fn default() -> Self {
        SpacesAroundOffset {
            inside: OffsetSpacing::None,
            outside: OffsetSpacing::None,
        }
    }
}

impl Fixer for SpacesAroundOffset {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\SpacesAroundOffsetFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/SpacesAroundOffsetFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let read =
            |key: &str, default: OffsetSpacing| match options.get(key).and_then(Value::as_str) {
                Some("none") => OffsetSpacing::None,
                Some("single") => OffsetSpacing::Single,
                Some("ignore") => OffsetSpacing::Ignore,
                _ => default,
            };
        Some(Box::new(SpacesAroundOffset {
            inside: read("inside", self.inside),
            outside: read("outside", self.outside),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let opens = offset_opens(s);
        for open in opens.into_iter().rev() {
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            changed |= fix_inside(s, open, close, self.inside);
            let is_behind_comment = s
                .prev_non_whitespace(open)
                .is_none_or(|p| s.at(p).is_comment());
            if !is_behind_comment {
                if self.outside == OffsetSpacing::None && s.kind(open - 1) == Kind::Whitespace {
                    s.remove_at(open - 1);
                    changed = true;
                } else {
                    changed |= fix_space(s, open, open - 1, self.outside);
                }
            }
        }
        changed
    }
}

/// The offsets, without those of a plain "$a[0]" in a string, where a space is no code.
fn offset_opens(s: &Stream) -> Vec<usize> {
    let mut opens = Vec::new();
    // for each open string, whether its "{" or "${" is open
    let mut strings: Vec<bool> = Vec::new();
    for i in 1..s.len() {
        let t = s.at(i);
        match t.part {
            Part::Head => strings.push(t.value.ends_with(b"{")),
            Part::Mid => {
                strings.pop();
                strings.push(t.value.ends_with(b"{"));
            }
            Part::Tail => {
                strings.pop();
            }
            Part::Whole => {
                let in_code = strings.last().is_none_or(|&is_open| is_open);
                if in_code && s.is_punct(Some(i), b"[") && s.is_offset_open(i) {
                    opens.push(i);
                }
            }
        }
    }
    opens
}

fn fix_inside(s: &mut Stream, open: usize, close: usize, spacing: OffsetSpacing) -> bool {
    if close == open + 1 || spacing == OffsetSpacing::Ignore {
        return false;
    }
    // "$a[ ]" never gets a space
    if close == open + 2 && s.kind(open + 1) == Kind::Whitespace {
        return fix_space(s, close, open + 1, OffsetSpacing::None);
    }
    let before_close = fix_space(s, close, close - 1, spacing);
    let after_open = fix_space(s, open + 1, open + 1, spacing);
    before_close || after_open
}

/// Fixes the space at i, or inserts it at insert. A line break stays.
fn fix_space(s: &mut Stream, insert: usize, i: usize, spacing: OffsetSpacing) -> bool {
    if s.kind(i) != Kind::Whitespace {
        if spacing == OffsetSpacing::Single {
            s.insert_at(insert, Token::new(Kind::Whitespace, b" "));
        }
        return spacing == OffsetSpacing::Single;
    }
    if !s.is_inline_space(i) {
        return false;
    }
    match spacing {
        OffsetSpacing::None => s.remove_at(i),
        OffsetSpacing::Single if &s.at(i).value[..] != b" " => s.set_value(i, *b" "),
        _ => return false,
    }
    true
}
