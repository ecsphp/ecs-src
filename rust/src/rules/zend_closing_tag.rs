use super::psr2_closing_tag_sniff::remove_final_close_tag;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::has_open_tag;
use crate::stream::Stream;

/// Removes a "?>" at the end of the file, also after inline HTML.
pub struct ZendClosingTag;

impl Fixer for ZendClosingTag {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Zend\Sniffs\Files\ClosingTagSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Zend/Sniffs/Files/ClosingTagSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        has_open_tag(s, false) && remove_final_close_tag(s)
    }
}
