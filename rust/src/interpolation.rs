//! Interpolated strings, which the lexer splits into their parts.

use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Index of the token that ends the interpolated string opened at i.
pub fn string_end(s: &Stream, i: usize) -> Option<usize> {
    let is_part = |j: usize, part: Part| s.kind(j) == Kind::String && s.at(j).part == part;
    if !is_part(i, Part::Head) {
        return None;
    }
    let tail = (i + 1..s.len()).find(|&j| is_part(j, Part::Tail));
    Some(tail.unwrap_or(s.len() - 1))
}

/// The tokens that are not inside of an interpolated string.
pub fn code_tokens(s: &Stream) -> Vec<usize> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        out.push(i);
        i = string_end(s, i).unwrap_or(i + 1).max(i + 1);
    }
    out
}
