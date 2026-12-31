use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts one blank line after "declare(strict_types=1);".
pub struct BlankLineAfterStrictTypes;

impl Fixer for BlankLineAfterStrictTypes {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Strict\BlankLineAfterStrictTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Strict/BlankLineAfterStrictTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let Some(end) = (0..s.len()).find_map(|i| strict_types_end(s, i)) else {
            return false;
        };
        let space = end + 1;
        if space + 1 >= s.len() || s.kind(space) == Kind::CloseTag {
            return false;
        }
        if s.kind(space) != Kind::Whitespace {
            s.insert_at(space, Token::new(Kind::Whitespace, b"\n\n"));
            return true;
        }
        if s.kind(space + 1) == Kind::CloseTag || s.at(space).value == b"\n\n" {
            return false;
        }
        s.set_value(space, b"\n\n");
        true
    }
}

/// The ";" when the token at i is the declare of strict_types.
fn strict_types_end(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_keyword(Some(i), b"declare") {
        return None;
    }
    let open = s
        .next_non_whitespace(i)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let close = s.match_forward(open)?;
    let is_strict_types =
        |j: usize| s.kind(j) == Kind::Ident && s.at(j).value.eq_ignore_ascii_case(b"strict_types");
    let end = s.next_non_whitespace(close)?;
    (s.is_punct(Some(end), b";") && (open..close).any(is_strict_types)).then_some(end)
}
