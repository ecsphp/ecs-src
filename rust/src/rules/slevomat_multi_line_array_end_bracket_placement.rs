use crate::array_items::opens_array;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Breaks the line after "[" in "[[", when the "]" are on different lines.
pub struct MultiLineArrayEndBracketPlacement;

impl Fixer for MultiLineArrayEndBracketPlacement {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Arrays\MultiLineArrayEndBracketPlacementSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Arrays/MultiLineArrayEndBracketPlacementSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let opens: Vec<usize> = (0..s.len()).filter(|&i| needs_break(s, i)).collect();
        let eol = line_end(s);
        for &open in opens.iter().rev() {
            s.insert_at(open + 1, Token::new(Kind::Whitespace, eol));
        }
        if !opens.is_empty() {
            relex(s);
        }
        !opens.is_empty()
    }
}

/// The brackets of the array that starts at i.
fn brackets(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = match s.is_keyword(Some(i), b"array") {
        true => s
            .next_meaningful(i)
            .filter(|&n| s.is_punct(Some(n), b"("))?,
        false => Some(i).filter(|&i| opens_array(s, i))?,
    };
    Some((open, s.match_forward(open)?))
}

fn needs_break(s: &Stream, open: usize) -> bool {
    let start = match s.is_punct(Some(open), b"(") {
        true => s
            .prev_meaningful(open)
            .filter(|&p| s.is_keyword(Some(p), b"array")),
        false => Some(open),
    };
    start
        .and_then(|start| brackets(s, start))
        .is_some_and(|(_, close)| {
            s.next_meaningful(open)
                .and_then(|next| brackets(s, next))
                .is_some_and(|(nested, nested_close)| {
                    breaks_between(s, open, nested) == 0
                        && breaks_between(s, nested_close, close) > 0
                })
        })
}
