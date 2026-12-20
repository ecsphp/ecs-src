use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::condition;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts the types of a catch: "catch (B | A $e)" -> "catch (A | B $e)".
pub struct CatchExceptionsOrder;

impl Fixer for CatchExceptionsOrder {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Exceptions/CatchExceptionsOrderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"catch") {
                continue;
            }
            let Some((open, close)) = condition(s, i) else {
                continue;
            };
            let types = caught_types(s, open, close);
            let mut names: Vec<Vec<u8>> = types
                .iter()
                .map(|&(start, end)| {
                    let parts: Vec<&[u8]> = s.tokens()[start..=end]
                        .iter()
                        .map(|t| t.value.as_slice())
                        .collect();
                    parts.concat()
                })
                .collect();
            if names.is_sorted_by_key(|name| sort_key(name)) {
                continue;
            }
            names.sort_by_key(|name| sort_key(name));
            for (&(start, end), name) in types.iter().zip(names).rev() {
                s.replace_range(start, end, vec![Token::new(Kind::Ident, name)]);
            }
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// First and last token of each type.
fn caught_types(s: &Stream, open: usize, close: usize) -> Vec<(usize, usize)> {
    let is_name = |i: usize| s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\");
    let mut types: Vec<(usize, usize)> = Vec::new();
    for i in (open + 1..close).filter(|&i| is_name(i)) {
        match types.last_mut() {
            Some((_, end)) if *end + 1 == i => *end = i,
            _ => types.push((i, i)),
        }
    }
    types
}

fn sort_key(name: &[u8]) -> Vec<Vec<u8>> {
    name.strip_prefix(b"\\")
        .unwrap_or(name)
        .split(|&c| c == b'\\')
        .map(<[u8]>::to_ascii_lowercase)
        .collect()
}
