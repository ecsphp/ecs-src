//! The "?" and ":" of ternary operators.

use crate::rules::{is_nullable_type, is_type_colon};
use crate::stream::Stream;
use crate::token::Kind;

/// The "?" and ":" of each ternary, in the order of the ":".
pub fn ternaries(s: &Stream) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut open: Vec<(usize, i32)> = Vec::new();
    let mut depth = 0;
    for i in 0..s.len() {
        if s.kind(i) != Kind::Punct {
            continue;
        }
        match s.at(i).value.as_slice() {
            b"(" | b"[" | b"{" => depth += 1,
            b")" | b"]" | b"}" => {
                depth -= 1;
                while open.last().is_some_and(|&(_, d)| d > depth) {
                    open.pop();
                }
            }
            b";" => {
                while open.last().is_some_and(|&(_, d)| d >= depth) {
                    open.pop();
                }
            }
            b"?" if !is_nullable_type(s, i) => open.push((i, depth)),
            b":" => {
                if let Some(&(question, d)) = open.last()
                    && d == depth
                    && !is_type_colon(s, i)
                    && !s.is_named_argument_colon(i)
                {
                    open.pop();
                    out.push((question, i));
                }
            }
            _ => {}
        }
    }
    out
}
