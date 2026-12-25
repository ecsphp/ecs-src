use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::line_end;
use crate::statements::{breaks_between, line_start, spaces_to_tabs, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts linesCount blank lines between an attribute and what it belongs to,
/// which with allowOnSameLine can also stay on its line.
#[derive(Clone, Copy, Default)]
pub struct AttributeAndTargetSpacing {
    pub lines_count: usize,
    pub allow_on_same_line: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(Value::Number(lines)) = options.get("linesCount") {
            let lines = lines.parse::<f64>().unwrap_or(0.0);
            f.lines_count = if lines > 0.0 { lines as usize } else { 0 };
        }
        if let Some(allow) = options.get("allowOnSameLine").and_then(Value::as_bool) {
            f.allow_on_same_line = allow;
        }
        Some(Box::new(f))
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
                let indent = match breaks {
                    0 if self.allow_on_same_line => continue,
                    0 => {
                        let line = line_start(s, target);
                        let len = line.len() - line.trim_ascii_start().len();
                        spaces_to_tabs(&line[..len])
                    }
                    _ if breaks == self.lines_count + 1 => continue,
                    _ => {
                        // all up to the line of the target goes, comments too
                        let Some(last) = (end + 1..target)
                            .rev()
                            .find(|&j| s.at(j).has_newline())
                            .filter(|&j| s.kind(j) == Kind::Whitespace)
                        else {
                            // the sniff would cut a comment in two
                            continue;
                        };
                        let v = &s.at(last).value;
                        let line = v.iter().rposition(|&c| c == b'\n').map_or(0, |at| at + 1);
                        let space = [newline.repeat(self.lines_count + 1), v[line..].to_vec()];
                        for j in (end + 1..=last).rev() {
                            s.remove_at(j);
                        }
                        s.insert_at(end + 1, Token::new(Kind::Whitespace, space.concat()));
                        changed = true;
                        continue;
                    }
                };
                let space = [newline.repeat(self.lines_count + 1), indent].concat();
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
