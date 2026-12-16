use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, split_binary_prefix};

/// Removes the space after "<<<": "<<< 'END'" -> "<<<'END'".
pub struct HereNowdocIdentifierSpacing;

impl Fixer for HereNowdocIdentifierSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\HereNowdocIdentifierSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/HereNowdocIdentifierSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::String || !t.opens_string() {
                continue;
            }
            let (prefix, rest) = split_binary_prefix(&t.value);
            let Some(after) = rest.strip_prefix(b"<<<") else {
                continue;
            };
            let spaces = after.iter().take_while(|c| matches!(c, b' ' | b'\t'));
            let spaces = spaces.count();
            if spaces > 0 {
                s.set_value(i, [prefix, b"<<<", &after[spaces..]].concat());
                changed = true;
            }
        }
        changed
    }
}
