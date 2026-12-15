use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Merges "unset($a); unset($b);" into "unset($a, $b);".
pub struct CombineConsecutiveUnsets;

impl Fixer for CombineConsecutiveUnsets {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\CombineConsecutiveUnsetsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/CombineConsecutiveUnsetsFixer.php")
    }

    fn priority(&self) -> i32 {
        24
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = s.len();
        while i > 0 {
            i -= 1;
            if !s.is_keyword(Some(i), b"unset") {
                continue;
            }
            match previous_unset(s, i) {
                Ok((unset, close)) => {
                    let Some(open) = (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"(")) else {
                        continue;
                    };
                    let Some(end) = s.match_forward(open) else {
                        continue;
                    };
                    merge(s, i, open, end, close);
                    changed = true;
                    i = unset + 1;
                }
                Err(reached) => i = reached,
            }
        }
        changed
    }
}

/// The unset and its ")" when one ends right before the unset at i, else the
/// index the search reached.
fn previous_unset(s: &Stream, i: usize) -> Result<(usize, usize), usize> {
    let semicolon = s.prev_meaningful(i).ok_or(i)?;
    if !s.is_punct(Some(semicolon), b";") {
        return Err(semicolon);
    }
    let close = s.prev_meaningful(semicolon).ok_or(i)?;
    if !s.is_punct(Some(close), b")") {
        return Err(close);
    }
    let unset = s
        .match_backward(close)
        .and_then(|open| s.prev_meaningful(open))
        .ok_or(i)?;
    if s.is_keyword(Some(unset), b"unset") {
        Ok((unset, close))
    } else {
        Err(unset)
    }
}

/// Moves the arguments in open..end of the unset at i before the ")" at close,
/// as CombineConsecutiveUnsetsFixer does, and clears the unset.
fn merge(s: &mut Stream, i: usize, open: usize, end: usize, close: usize) {
    let arguments: Vec<Token> = s.tokens()[open + 1..end].to_vec();
    for j in open + 1..end {
        s.clear(j);
    }
    let mut added = arguments.len();
    s.insert_slice_at(close, arguments);
    if s.kind(close) != Kind::Whitespace {
        s.insert_at(close, Token::new(Kind::Whitespace, b" "));
        added += 1;
    }
    match s.prev_meaningful(close) {
        // the previous unset has a trailing comma
        Some(comma) if s.is_punct(Some(comma), b",") => {
            if s.kind(comma + 1) == Kind::Whitespace {
                s.clear_and_merge_space(comma + 1);
            }
        }
        _ => {
            s.insert_at(close, Token::new(Kind::Punct, b","));
            added += 1;
        }
    }
    for j in [i, open, end] {
        s.clear_and_merge_space(j + added);
    }
    if let Some(semicolon) = s
        .next_meaningful(end + added)
        .filter(|&n| s.is_punct(Some(n), b";"))
    {
        s.clear_and_merge_space(semicolon);
    }
}
