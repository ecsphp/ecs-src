use std::collections::BTreeMap;

use crate::array_items::opens_array;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::is_one_column;
use crate::interpolation::{code_tokens, string_end};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// spacesAroundBrackets spaces inside the brackets of an array on one line,
/// none before and one after its commas, and with enableEmptyArrayCheck none
/// in an empty array.
#[derive(Clone, Copy, Default)]
pub struct SingleLineArrayWhitespace {
    pub spaces_around_brackets: usize,
    pub enable_empty_array_check: bool,
}

impl Fixer for SingleLineArrayWhitespace {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Arrays/SingleLineArrayWhitespaceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(Value::Number(spaces)) = options.get("spacesAroundBrackets") {
            // as Go's int(float64): toward zero, and no array has a negative width
            let spaces = spaces.parse::<f64>().unwrap_or(0.0);
            f.spaces_around_brackets = if spaces > 0.0 { spaces as usize } else { 0 };
        }
        if let Some(enable) = options
            .get("enableEmptyArrayCheck")
            .and_then(Value::as_bool)
        {
            f.enable_empty_array_check = enable;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut edits = BTreeMap::new();
        let mut skip_to = 0;
        for i in code_tokens(s) {
            if i < skip_to {
                continue;
            }
            let Some((open, close)) = array_at(s, i) else {
                continue;
            };
            if s.tokens()[open..close].iter().any(Token::has_newline) {
                // with the arrays in it
                skip_to = close;
            } else if s.next_non_whitespace(open) != Some(close) {
                if !space_items(s, open, close, self.spaces_around_brackets, &mut edits) {
                    return false;
                }
                skip_to = open + 1;
            } else if self.enable_empty_array_check {
                for j in open + 1..close {
                    edits.insert(j, Edit::Spaces(0));
                }
            }
        }
        let changed = !edits.is_empty();
        let spaces = |n: usize| Token::new(Kind::Whitespace, b" ".repeat(n));
        for (i, edit) in edits.into_iter().rev() {
            match edit {
                Edit::Spaces(0) => s.remove_at(i),
                Edit::Spaces(n) => s.set(i, spaces(n)),
                Edit::InsertSpacesAfter(n) => s.insert_at(i + 1, spaces(n)),
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

enum Edit {
    Spaces(usize),
    InsertSpacesAfter(usize),
}

/// The brackets of the array whose "[" or "array" is at i.
fn array_at(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = if s.is_keyword(Some(i), b"array") {
        s.next_meaningful(i)
            .filter(|&open| s.is_punct(Some(open), b"("))?
    } else if opens_array(s, i) || starts_statement(s, i) {
        i
    } else {
        return None;
    };
    Some((open, s.match_forward(open)?))
}

/// The "[" of "if ($a) [$b] = $c;" or of a destructuring after a block.
fn starts_statement(s: &Stream, i: usize) -> bool {
    let Some(prev) = s.prev_meaningful(i).filter(|_| s.is_punct(Some(i), b"[")) else {
        return false;
    };
    if s.is_punct(Some(prev), b")") {
        return s.closes_scope_condition(prev);
    }
    s.is_punct(Some(prev), b"}")
        && s.match_backward(prev)
            .and_then(|open| s.prev_meaningful(open))
            .is_some_and(|p| {
                s.kind(p) != Kind::Variable && !s.is_any_punct(Some(p), &[b"->", b"?->", b"::"])
            })
}

/// False when the sniff never settles on the array, so ECS leaves the file as it is.
fn space_items(
    s: &Stream,
    open: usize,
    close: usize,
    spaces: usize,
    edits: &mut BTreeMap<usize, Edit>,
) -> bool {
    let is_space = |i: usize| s.kind(i) == Kind::Whitespace;
    // the space wanted after "[" and the one unwanted before "," take turns
    let first = s.next_non_whitespace(open);
    if spaces > 0
        && s.is_punct(first, b",")
        && first.and_then(|comma| s.next_non_whitespace(comma)) != Some(close)
    {
        return false;
    }
    for (space, after) in [(open + 1, open), (close - 1, close - 1)] {
        if !is_space(space) {
            if spaces > 0 {
                edits.insert(after, Edit::InsertSpacesAfter(spaces));
            }
        } else if s.phpcs_width(space) != spaces {
            edits.insert(space, Edit::Spaces(spaces));
        }
    }
    let mut j = open;
    while j + 1 < close {
        j += 1;
        let end = if s.is_punct(Some(j), b"(") {
            s.match_forward(j)
        } else {
            string_end(s, j).or_else(|| array_at(s, j).map(|(_, close)| close))
        };
        if let Some(end) = end {
            j = end;
            continue;
        }
        if !s.is_punct(Some(j), b",") {
            continue;
        }
        if s.next_non_whitespace(j) == Some(close) {
            return true;
        }
        if is_space(j - 1) && !s.is_punct(Some(j - 2), b",") {
            edits.insert(j - 1, Edit::Spaces(0));
        }
        if !is_space(j + 1) {
            edits.insert(j, Edit::InsertSpacesAfter(1));
        } else if !is_one_column(s, j + 1) {
            edits.insert(j + 1, Edit::Spaces(1));
        }
    }
    true
}
