use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::class_body_open;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the blank lines after the opening brace of a class, interface, trait
/// or enum.
pub struct OpeningBraceSpace;

impl Fixer for OpeningBraceSpace {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\OpeningBraceSpaceSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Classes/OpeningBraceSpaceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some(open) = class_body_open(s, i).filter(|open| open + 2 < s.len()) else {
                continue;
            };
            let v = &s.at(open + 1).value;
            let first = v.iter().position(|&c| c == b'\n');
            let last = v.iter().rposition(|&c| c == b'\n');
            if s.kind(open + 1) == Kind::Whitespace
                && let (Some(first), Some(last)) = (first, last)
                && first < last
            {
                let fixed = [&v[..=first], &v[last + 1..]].concat();
                s.set_value(open + 1, fixed);
                changed = true;
            }
        }
        changed
    }
}
