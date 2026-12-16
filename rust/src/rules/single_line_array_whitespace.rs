use std::collections::BTreeMap;

use crate::array_items::opens_array;
use crate::calls::{relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::is_one_column;
use crate::interpolation::{code_tokens, string_end};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// No space inside the brackets of an array on one line, none before and one
/// after its commas.
pub struct SingleLineArrayWhitespace;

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
                space_items(s, open, close, &mut edits);
                skip_to = open + 1;
            }
        }
        let changed = !edits.is_empty();
        for (i, edit) in edits.into_iter().rev() {
            match edit {
                Edit::Remove => s.remove_at(i),
                Edit::OneSpace => s.set(i, space()),
                Edit::InsertSpaceAfter => s.insert_at(i + 1, space()),
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

enum Edit {
    Remove,
    OneSpace,
    InsertSpaceAfter,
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

fn space_items(s: &Stream, open: usize, close: usize, edits: &mut BTreeMap<usize, Edit>) {
    let is_space = |i: usize| s.kind(i) == Kind::Whitespace;
    for i in [open + 1, close - 1] {
        if is_space(i) {
            edits.insert(i, Edit::Remove);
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
            return;
        }
        if is_space(j - 1) && !s.is_punct(Some(j - 2), b",") {
            edits.insert(j - 1, Edit::Remove);
        }
        if !is_space(j + 1) {
            edits.insert(j, Edit::InsertSpaceAfter);
        } else if !is_one_column(s, j + 1) {
            edits.insert(j + 1, Edit::OneSpace);
        }
    }
}
