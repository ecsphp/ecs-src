use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::cast_close;
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Removes the whitespace before and inside an offset: "$a [ 0 ]" -> "$a[0]".
pub struct ArrayBracketSpacingSniff;

impl Fixer for ArrayBracketSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Arrays\ArrayBracketSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Arrays/ArrayBracketSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut open_strings = 0;
        let mut i = 0;
        while i < s.len() {
            let t = s.at(i);
            if t.kind == Kind::String {
                match t.part {
                    Part::Head => open_strings += 1,
                    Part::Tail => open_strings -= 1,
                    _ => {}
                }
            } else if open_strings <= 0
                && s.is_punct(Some(i), b"[")
                && !opens_short_array(s, i)
                && let Some(close) = s.match_forward(i)
            {
                if s.is_phpcs_space(close - 1) {
                    s.drop_phpcs_space(close - 1);
                    changed = true;
                }
                if s.kind(i + 1) == Kind::Whitespace {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if i > 0 && s.is_phpcs_space(i - 1) {
                    i -= usize::from(s.drop_phpcs_space(i - 1));
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}

/// The "[" at i is a T_OPEN_SHORT_ARRAY for PHP_CodeSniffer.
fn opens_short_array(s: &Stream, i: usize) -> bool {
    let Some(p) = s.prev_meaningful(i) else {
        return true;
    };
    let prev = s.at(p);
    match prev.kind {
        Kind::Variable => false,
        Kind::Ident => matches!(
            prev.value.to_ascii_lowercase().as_slice(),
            b"exit" | b"die" | b"eval" | b"self" | b"parent" | b"true" | b"false" | b"null"
        ),
        Kind::String => !prev.value.ends_with(b"'") && !prev.value.ends_with(b"\""),
        Kind::Punct => match prev.value.as_slice() {
            b"]" | b"->" | b"?->" => false,
            b")" => {
                s.closes_scope_condition(p)
                    || s.match_backward(p)
                        .is_some_and(|open| cast_close(s, open).is_some())
            }
            b"}" => closes_scope(s, p),
            _ => true,
        },
        _ => true,
    }
}

/// The "}" at i ends a body, not a dynamic name or an anonymous class.
fn closes_scope(s: &Stream, i: usize) -> bool {
    let Some(open) = s.match_backward(i) else {
        return false;
    };
    let prev = s.prev_non_whitespace(open);
    if s.is_any_punct(prev, &[b"->", b"?->", b"::", b"$"]) {
        return false;
    }
    for j in (0..open).rev() {
        if s.is_keyword(Some(j), b"class") {
            return !s.is_keyword(s.prev_non_whitespace(j), b"new");
        }
        if s.is_any_punct(Some(j), &[b";", b"{", b"}"]) {
            break;
        }
    }
    true
}
