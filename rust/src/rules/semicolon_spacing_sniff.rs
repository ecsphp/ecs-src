use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Moves a ";" next to the code it ends: "$a /* b */ ;" -> "$a; /* b */".
pub struct SemicolonSpacingSniff;

impl Fixer for SemicolonSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SemicolonSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/SemicolonSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            // a token can go along the way
            if !s.is_punct(Some(i).filter(|&i| i < s.len()), b";") || !s.at(i - 1).is_trivia() {
                continue;
            }
            let for_open = for_paren(s, i);
            let end = if for_open.is_some() {
                s.prev_non_whitespace(i)
            } else {
                s.prev_meaningful(i)
            };
            let Some(end) = end else { continue };
            if end == i - 1
                || s.at(end).value == b";"
                || Some(end) == for_open
                || opens_scope(s, end)
            {
                continue;
            }
            let semicolon = s.at(i).clone();
            s.remove_at(i);
            if s.kind(i - 1) == Kind::Whitespace {
                s.drop_phpcs_space(i - 1);
            }
            s.insert_at(end + 1, semicolon);
            changed = true;
        }
        changed
    }
}

/// The "(" of the "for (...)" that the token at i is directly in.
fn for_paren(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 {
        j -= 1;
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            j = s.match_backward(j).unwrap_or(j);
        } else if s.is_punct(Some(j), b"(") {
            return s.is_keyword(s.prev_non_whitespace(j), b"for").then_some(j);
        }
    }
    None
}

/// The token at i is a "{" or ":" that starts a body.
fn opens_scope(s: &Stream, i: usize) -> bool {
    let Some(p) = s.prev_non_whitespace(i) else {
        return false;
    };
    if s.is_punct(Some(i), b"{") {
        let not_owners: &[&[u8]] = &[b";", b"{", b"}", b":", b"->", b"?->", b"::", b"$"];
        return !matches!(s.kind(p), Kind::OpenTag | Kind::Variable)
            && !s.is_any_punct(Some(p), not_owners);
    }
    if !s.is_punct(Some(i), b":") {
        return false;
    }
    if s.is_keyword(Some(p), b"else") {
        return true;
    }
    if s.at(p).value == b")" {
        return s.closes_scope_condition(p);
    }
    ends_case_label(s, i)
}

/// The ":" at i ends "case ..." or "default".
fn ends_case_label(s: &Stream, i: usize) -> bool {
    let mut j = i;
    while j > 0 {
        j -= 1;
        if s.is_any_keyword(Some(j), &[b"case", b"default"]) {
            return true;
        }
        if s.is_any_punct(Some(j), &[b")", b"]"]) {
            let Some(open) = s.match_backward(j) else {
                return false;
            };
            j = open;
        } else if s.is_any_punct(Some(j), &[b"}", b";", b"{", b"?", b":"]) {
            return false;
        }
    }
    false
}
