use crate::calls::{punct, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::class_body_open;
use crate::phpcs::line_end;
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the "{" of a class at the end of the line with its name.
pub struct OpeningBraceSameLineSniff;

impl Fixer for OpeningBraceSameLineSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Classes\OpeningBraceSameLineSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Classes/OpeningBraceSameLineSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let opens: Vec<usize> = (0..s.len())
            .filter(|&i| s.is_class_like(i) && !s.is_anonymous_class(i))
            .filter_map(|i| class_body_open(s, i))
            .filter(|&open| s.match_forward(open).is_some())
            .collect();
        let eol = line_end(s);
        let mut changed = false;
        for open in opens.into_iter().rev() {
            changed |= fix_brace(s, open, eol);
        }
        changed
    }
}

fn fix_brace(s: &mut Stream, open: usize, eol: &[u8]) -> bool {
    let Some(last) = s.prev_non_whitespace(open) else {
        return false;
    };
    let has_content = s
        .next_non_whitespace(open)
        .is_some_and(|next| !s.is_punct(Some(next), b"}") && breaks_between(s, open, next) == 0);
    if breaks_between(s, last, open) > 0 {
        // the brace would become a part of the comment
        if s.at(last).is_line_comment() {
            return false;
        }
        if has_content {
            s.set(open, Token::new(Kind::Whitespace, eol));
        } else {
            s.remove_at(open);
        }
        s.insert_slice_at(last + 1, vec![space(), punct(b"{")]);
        return true;
    }
    let next = s.next_non_whitespace(open);
    if next == s.match_forward(open) && next.is_some_and(|next| breaks_between(s, open, next) == 0)
    {
        return false;
    }
    if has_content {
        s.insert_at(open + 1, Token::new(Kind::Whitespace, eol));
    }
    if s.kind(open - 1) != Kind::Whitespace {
        s.insert_at(open, space());
    } else if s.phpcs_width(open - 1) != 1 {
        s.set(open - 1, space());
    } else {
        return has_content;
    }
    true
}
