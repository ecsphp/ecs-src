use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts one space around "&&", "||", "and", "or" and "xor", but keeps line breaks.
pub struct LogicalOperatorSpacingSniff;

impl Fixer for LogicalOperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\LogicalOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/LogicalOperatorSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_punct(Some(i), &[b"&&", b"||"])
                || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
            {
                if i + 1 < s.len() {
                    if s.kind(i + 1) != Kind::Whitespace {
                        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                        changed = true;
                    } else {
                        changed |= squeeze(s, i + 1);
                    }
                }
                if i > 0 {
                    if s.is_phpcs_space(i - 1) {
                        changed |= squeeze(s, i - 1);
                    } else {
                        if s.kind(i - 1) == Kind::Whitespace {
                            let v = [&s.at(i - 1).value[..], b" "].concat();
                            s.set_value(i - 1, v);
                        } else {
                            s.insert_at(i, Token::new(Kind::Whitespace, b" "));
                            i += 1;
                        }
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed
    }
}

/// Makes whitespace within a line one column wide.
fn squeeze(s: &mut Stream, i: usize) -> bool {
    if s.at(i).has_newline() || s.phpcs_width(i) == 1 {
        return false;
    }
    s.set_value(i, b" ");
    true
}
