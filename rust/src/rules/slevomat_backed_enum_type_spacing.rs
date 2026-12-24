use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// "enum A :string" -> "enum A: string", or with the spaces counts of the options.
#[derive(Clone, Copy)]
pub struct BackedEnumTypeSpacing {
    pub spaces_before_colon: usize,
    pub spaces_before_type: usize,
}

impl Default for BackedEnumTypeSpacing {
    fn default() -> Self {
        BackedEnumTypeSpacing {
            spaces_before_colon: 0,
            spaces_before_type: 1,
        }
    }
}

impl Fixer for BackedEnumTypeSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/BackedEnumTypeSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let count = |key: &str, default: usize| match options.get(key) {
            Some(Value::Number(n)) => n.parse::<f64>().map_or(0, |n| n.max(0.0) as usize),
            _ => default,
        };
        Some(Box::new(BackedEnumTypeSpacing {
            spaces_before_colon: count("spacesCountBeforeColon", self.spaces_before_colon),
            spaces_before_type: count("spacesCountBeforeType", self.spaces_before_type),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"enum") || !s.is_class_like(i) {
                continue;
            }
            let Some(colon) = s
                .next_punct(i, &[b":", b"{"])
                .filter(|&colon| s.is_punct(Some(colon), b":"))
            else {
                continue;
            };
            changed |= set_spaces(s, colon + 1, self.spaces_before_type);
            let has_space = s.kind(colon - 1) == Kind::Whitespace;
            let before = colon - usize::from(has_space);
            if !s.at(before - 1).is_comment() {
                changed |= set_spaces(s, before, self.spaces_before_colon);
            }
        }
        changed
    }
}

/// Leaves count spaces at i, where whitespace stands or is to stand.
fn set_spaces(s: &mut Stream, i: usize, count: usize) -> bool {
    let spaces = b" ".repeat(count);
    if s.kind(i) != Kind::Whitespace {
        if count > 0 {
            s.insert_at(i, Token::new(Kind::Whitespace, spaces));
        }
        return count > 0;
    }
    if s.phpcs_width(i) == count && !s.at(i).has_newline() {
        return false;
    }
    match count {
        0 => s.remove_at(i),
        _ => s.set_value(i, spaces),
    }
    true
}
