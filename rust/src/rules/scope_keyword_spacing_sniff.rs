use crate::calls::{relex, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::statements::{breaks_between, with_joined_space};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space after "public", "static", "final" and the like.
pub struct ScopeKeywordSpacingSniff;

impl Fixer for ScopeKeywordSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ScopeKeywordSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/ScopeKeywordSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            for i in (0..s.len()).rev() {
                if !is_modifier(s, i) || is_left_alone(s, i) {
                    continue;
                }
                if s.kind(i + 1) != Kind::Whitespace {
                    s.insert_at(i + 1, space());
                    changed = true;
                } else if s.at(i + 1).has_newline() || s.phpcs_width(i + 1) != 1 {
                    s.set_value(i + 1, b" ");
                    changed = true;
                }
            }
            if changed {
                relex(s);
            }
            changed
        })
    }
}

fn is_modifier(s: &Stream, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"static",
        b"abstract",
        b"final",
        b"readonly",
        b"public(set)",
        b"protected(set)",
        b"private(set)",
    ];
    s.is_any_keyword(Some(i), WORDS)
}

fn is_left_alone(s: &Stream, i: usize) -> bool {
    let Some(next) = s.next_meaningful(i) else {
        return true;
    };
    let prev = s.prev_meaningful(i);
    if s.is_keyword(Some(i), b"static")
        && (s.is_punct(Some(next), b"::")
            || s.is_any_keyword(prev, &[b"new", b"instanceof"])
            || s.is_any_punct(prev, &[b"|", b"?", b"&"])
            || s.is_punct(prev, b":") && prev.is_some_and(|p| s.is_return_type_colon(p)))
    {
        return true;
    }
    s.is_keyword(prev, b"as") || s.kind(next) == Kind::Variable && is_property_list(s, i, next)
}

/// "public $a,\n $b;" with each property on a line of its own
fn is_property_list(s: &Stream, i: usize, first: usize) -> bool {
    if s.enclosing_parameter_list(i).is_some() {
        return false;
    }
    let Some(end) = (first..s.len()).find(|&j| s.is_punct(Some(j), b";")) else {
        return true;
    };
    (first + 1..end).any(|j| s.kind(j) == Kind::Variable)
        && breaks_between(s, i, first) > 0
        && breaks_between(s, first, end) > 0
}
