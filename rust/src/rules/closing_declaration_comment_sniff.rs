use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{class_body_open, function_body};
use crate::phpcs::{is_annotation, line_end};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comment like "//end foo()" or "//end class" after the "}" of a declaration.
pub struct ClosingDeclarationCommentSniff;

impl Fixer for ClosingDeclarationCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\ClosingDeclarationCommentSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/ClosingDeclarationCommentSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut ends: Vec<(usize, Vec<u8>)> =
            (0..s.len()).filter_map(|i| closing_comment(s, i)).collect();
        ends.sort();
        let eol = line_end(s);
        let mut changed = false;
        for (close, comment) in ends.iter().rev() {
            changed |= add_comment(s, *close, comment, eol);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "}" of what the keyword at i declares, with its comment.
fn closing_comment(s: &Stream, i: usize) -> Option<(usize, Vec<u8>)> {
    if let Some((_, close)) = function_body(s, i) {
        let mut name = s.next_meaningful(i)?;
        if s.is_punct(Some(name), b"&") {
            name = s.next_meaningful(name)?;
        }
        let is_named = s.kind(name) == Kind::Ident;
        return is_named.then(|| (close, [b"//end ", &s.at(name).value[..], b"()"].concat()));
    }
    if !s.is_class_like(i) || s.is_anonymous_class(i) {
        return None;
    }
    let close = s.match_forward(class_body_open(s, i)?)?;
    let word = s.at(i).value.to_ascii_lowercase();
    Some((close, [b"//end ", &word[..]].concat()))
}

fn add_comment(s: &mut Stream, close: usize, comment: &[u8], eol: &[u8]) -> bool {
    let at = close + 1;
    let is_replaced =
        at < s.len() && s.kind(at) == Kind::Comment && !is_annotation(&s.at(at).value);
    if is_replaced {
        if s.at(at).value.trim_ascii_end() == comment {
            return false;
        }
        s.set_value(at, comment);
    } else {
        let is_same = |next: &usize| {
            s.kind(*next) == Kind::Comment && s.at(*next).value.trim_ascii_end() == comment
        };
        if let Some(next) = s.next_non_whitespace(close).filter(is_same) {
            (at..next).for_each(|i| s.clear(i));
        } else {
            s.insert_at(at, Token::new(Kind::Comment, comment));
        }
    }
    // what follows must not become a part of the comment
    let ends_line = s.tokens()[at + 1..]
        .iter()
        .find(|t| t.kind != Kind::Whitespace || t.has_newline())
        .is_none_or(|t| matches!(t.kind, Kind::Whitespace | Kind::CloseTag));
    if !ends_line && !s.at(at).value.is_empty() {
        s.insert_at(at + 1, Token::new(Kind::Whitespace, eol));
    }
    true
}
