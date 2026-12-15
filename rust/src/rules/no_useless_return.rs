use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes a bare "return;" at the end of a function, method or closure body.
pub struct NoUselessReturn;

impl Fixer for NoUselessReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ReturnNotation\NoUselessReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ReturnNotation/NoUselessReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        -18
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"return")
                && !s.is_member_name(i)
                && let Some(semicolon) = s
                    .next_non_whitespace(i)
                    .filter(|&n| s.is_punct(Some(n), b";"))
                && let Some(close) = s
                    .next_non_whitespace(semicolon)
                    .filter(|&n| s.is_punct(Some(n), b"}"))
                && s.match_backward(close)
                    .is_some_and(|open| opens_function_body(s, open))
            {
                s.replace_range(i, semicolon, Vec::new());
                changed = true;
                continue;
            }
            i += 1;
        }
        changed
    }
}

/// Walks the header back from the "{" to the keyword that governs it.
fn opens_function_body(s: &Stream, brace: usize) -> bool {
    // "$o->{$p}" and "${$p}" are dynamic access, not a block
    if let Some(p) = s.prev_meaningful(brace)
        && (s.at(p).is(Kind::Variable, b"$")
            || matches!(s.at(p).value.as_slice(), b"->" | b"?->" | b"::"))
    {
        return false;
    }
    let mut j = brace;
    while j > 0 {
        j -= 1;
        let t = s.at(j);
        if t.kind == Kind::Punct {
            match t.value.as_slice() {
                b")" => match s.match_backward(j) {
                    Some(open) => j = open,
                    None => return false,
                },
                b";" | b"{" | b"}" => return false,
                _ => {}
            }
        } else if t.kind == Kind::Keyword {
            match t.value.to_ascii_lowercase().as_slice() {
                b"function" => return true,
                b"class" | b"interface" | b"trait" | b"enum" | b"if" | b"elseif" | b"else"
                | b"for" | b"foreach" | b"while" | b"do" | b"switch" | b"try" | b"catch"
                | b"finally" | b"match" => return false,
                _ => {}
            }
        }
    }
    false
}
