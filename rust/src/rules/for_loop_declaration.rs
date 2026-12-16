use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Spaces the head of a for loop: "for ( $i = 0;$i < 1 ; $i++ )" to "for ($i = 0; $i < 1; $i++)".
pub struct ForLoopDeclaration;

impl Fixer for ForLoopDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ForLoopDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.is_keyword(Some(i), b"for") {
                changed |= space_head(s, i);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn space_head(s: &mut Stream, keyword: usize) -> bool {
    let Some(open) = s.next_punct(keyword, &[b"("]) else {
        return false;
    };
    let Some(mut close) = s.match_forward(open) else {
        return false;
    };
    let semicolons = semicolons(s, open, close);
    let mut changed = false;

    // a line comment before the ")" needs its line break
    if s.kind(close - 1) == Kind::Whitespace && !ends_with_line_comment(s, close) {
        s.remove_at(close - 1);
        close -= 1;
        changed = true;
    }
    for (n, &semicolon) in semicolons.iter().enumerate().rev() {
        // the space before the ")" is gone by now
        let next = s.next_non_whitespace(semicolon).unwrap_or(close);
        let is_last_part = n == 1 && next == close;
        if !is_last_part && !s.is_punct(Some(next), b";") {
            changed |= put_one_space_after(s, semicolon);
        }
        if s.is_phpcs_space(semicolon - 1) {
            s.drop_phpcs_space(semicolon - 1);
            changed = true;
        }
    }
    if s.kind(open + 1) == Kind::Whitespace {
        s.remove_at(open + 1);
        changed = true;
    }
    changed
}

/// The two semicolons between the parts, not those in a closure.
fn semicolons(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = open + 1;
    while i < close && out.len() < 2 {
        if s.is_punct(Some(i), b";") {
            out.push(i);
        } else if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    out
}

fn ends_with_line_comment(s: &Stream, close: usize) -> bool {
    s.prev_non_whitespace(close)
        .is_some_and(|p| s.at(p).is_comment())
        && s.at(close - 1).has_newline()
}

fn put_one_space_after(s: &mut Stream, i: usize) -> bool {
    let is_space = s.kind(i + 1) == Kind::Whitespace;
    if is_space && !s.at(i + 1).has_newline() && s.phpcs_width(i + 1) == 1 {
        return false;
    }
    set_space_after(s, i, b" ")
}
