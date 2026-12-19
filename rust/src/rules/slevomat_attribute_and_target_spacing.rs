use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::statements::{breaks_between, line_start, spaces_to_tabs, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts what an attribute belongs to on the next line.
pub struct AttributeAndTargetSpacing;

impl Fixer for AttributeAndTargetSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Attributes/AttributeAndTargetSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            if !s.tokens().iter().any(|t| t.kind == Kind::AttributeStart) {
                return false;
            }

            let newline = line_end(s);
            let mut changed = false;
            for end in (0..s.len()).rev() {
                if s.kind(end) != Kind::AttributeEnd {
                    continue;
                }
                let target = (end + 1..s.len())
                    .find(|&j| !matches!(s.kind(j), Kind::Whitespace | Kind::Comment));
                let Some(target) = target.filter(|&j| s.kind(j) != Kind::AttributeStart) else {
                    continue;
                };
                let breaks = breaks_between(s, end, target);
                let space = match breaks {
                    0 => {
                        let line = line_start(s, target);
                        let len = line.len() - line.trim_ascii_start().len();
                        [newline, &spaces_to_tabs(&line[..len])].concat()
                    }
                    1 => continue,
                    // the sniff would delete the comment
                    _ if s.has_comment(end, target) => continue,
                    _ => {
                        let v = &s.at(end + 1).value;
                        let line = v.iter().rposition(|&c| c == b'\n').map_or(0, |at| at + 1);
                        [newline, &v[line..]].concat()
                    }
                };
                s.insert_at(target, Token::new(Kind::Whitespace, space));
                if s.kind(end + 1) == Kind::Whitespace {
                    s.remove_at(end + 1);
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
