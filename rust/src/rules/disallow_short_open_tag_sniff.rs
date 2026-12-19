use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes "<?php echo" for "<?=".
pub struct DisallowShortOpenTagSniff;

impl Fixer for DisallowShortOpenTagSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowShortOpenTagSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/PHP/DisallowShortOpenTagSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let is_echo = s.kind(i) == Kind::OpenTag && s.at(i).value == b"<?=";
            let value = s.next_meaningful(i);
            if !is_echo || value.is_none_or(|value| s.kind(value) == Kind::CloseTag) {
                continue;
            }
            let has_space = s.kind(i + 1) == Kind::Whitespace;
            let tag: &[u8] = if has_space {
                b"<?php echo"
            } else {
                b"<?php echo "
            };
            s.set_value(i, tag);
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}
