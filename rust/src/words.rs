//! Keeps words apart when the code between them goes away.

use crate::calls::space;
use crate::stream::Stream;

/// The two values would become one name or number: "return" and "new".
pub fn would_glue(left: &[u8], right: &[u8]) -> bool {
    let is_word =
        |c: Option<&u8>| c.is_some_and(|&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric());
    is_word(left.last()) && is_word(right.first())
}

/// Turns the cleared token at i into a space when the code around it would glue.
pub fn keep_apart(s: &mut Stream, i: usize) {
    let is_filled = |j: &usize| !s.at(*j).value.is_empty();
    let prev = (0..i).rev().find(is_filled);
    let next = (i..s.len()).find(is_filled);
    if let (Some(prev), Some(next)) = (prev, next)
        && would_glue(&s.at(prev).value, &s.at(next).value)
    {
        s.set(i, space());
    }
}

/// Clears the parenthesis at i.
pub fn clear_parenthesis(s: &mut Stream, i: usize) {
    s.clear_and_merge_space(i);
    keep_apart(s, i);
}
