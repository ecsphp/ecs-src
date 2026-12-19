use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::statements::{breaks_between, line_start, spaces_to_tabs, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each "#[...]" on its own line.
pub struct DisallowMultipleAttributesPerLine;

impl Fixer for DisallowMultipleAttributesPerLine {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Attributes\DisallowMultipleAttributesPerLineSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Attributes/DisallowMultipleAttributesPerLineSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let newline = line_end(s);
            let mut changed = false;
            let mut i = 0;
            while i < s.len() {
                let open = i;
                i += 1;
                let Some(close) = s.attribute_end(open) else {
                    continue;
                };
                let Some(next) = s.next_meaningful(close) else {
                    break;
                };
                if s.kind(next) != Kind::AttributeStart || breaks_between(s, close, next) > 0 {
                    continue;
                }
                let line = line_start(s, open);
                let indent = line.len() - line.trim_ascii_start().len();
                let space = [newline, &spaces_to_tabs(&line[..indent])].concat();
                s.insert_at(next, Token::new(Kind::Whitespace, space));
                if s.kind(next - 1) == Kind::Whitespace {
                    s.remove_at(next - 1);
                }
                changed = true;
            }
            if changed {
                relex(s);
            }
            changed
        })
    }
}
