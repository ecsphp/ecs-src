use super::ternary_operator_spaces::{is_nullable_type, is_type_colon};
use crate::array_items::ensure_whitespace;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// The spaces before a colon.
#[derive(Clone, Copy, PartialEq)]
pub enum BeforeColon {
    None,
    One,
    /// Leaves the colon alone, with the space after it.
    Ignore,
}

/// Puts the spaces around the colon of a return or enum type, a named argument and
/// a case: "function f() :int" -> "function f(): int", "case 1 :" -> "case 1:".
#[derive(Clone, Copy)]
pub struct ColonSpace {
    pub case: BeforeColon,
    pub named_argument: BeforeColon,
    pub return_type: BeforeColon,
}

impl Default for ColonSpace {
    fn default() -> Self {
        ColonSpace {
            case: BeforeColon::None,
            named_argument: BeforeColon::None,
            return_type: BeforeColon::None,
        }
    }
}

impl Fixer for ColonSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\ColonSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/ColonSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -17
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let read = |key: &str, default: BeforeColon| match options.get(key).and_then(Value::as_str)
        {
            Some("none") => BeforeColon::None,
            Some("one") => BeforeColon::One,
            Some("ignore") => BeforeColon::Ignore,
            _ => default,
        };
        Some(Box::new(ColonSpace {
            case: read("space_before_case", self.case),
            named_argument: read("space_before_named_argument", self.named_argument),
            return_type: read("space_before_return_type", self.return_type),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if !s.is_punct(Some(i), b":") {
                continue;
            }
            let before = if s.is_return_type_colon(i) || s.is_enum_type_colon(i) {
                self.return_type
            } else if s.is_named_argument_colon(i) {
                self.named_argument
            } else {
                continue;
            };
            if before != BeforeColon::Ignore {
                changed |= ensure_whitespace(s, i + 1, 0, b" ");
                changed |= fix_before(s, i, before);
            }
        }
        if self.case != BeforeColon::Ignore && s.index().has_word(b"switch") {
            let labels = find_labels(s).unwrap_or_default();
            let mut colons: Vec<usize> = labels
                .into_iter()
                .filter_map(|label| label_colon(s, label))
                .collect();
            colons.sort_unstable();
            for colon in colons.into_iter().rev() {
                let is_behind_comment = s
                    .prev_non_whitespace(colon)
                    .is_some_and(|p| s.at(p).is_comment());
                changed |= !is_behind_comment && fix_before(s, colon, self.case);
            }
        }
        changed
    }
}

/// Fixes the space before the colon, a space behind a comment stays.
fn fix_before(s: &mut Stream, colon: usize, before: BeforeColon) -> bool {
    let one = before == BeforeColon::One;
    if s.kind(colon - 1) != Kind::Whitespace {
        return one && ensure_whitespace(s, colon, 0, b" ");
    }
    if s.prev_non_whitespace(colon)
        .is_some_and(|p| s.at(p).is_comment())
    {
        return false;
    }
    if one {
        return ensure_whitespace(s, colon - 1, 0, b" ");
    }
    s.remove_at(colon - 1);
    true
}

/// The ":" or ";" of the case or default at i.
fn label_colon(s: &Stream, i: usize) -> Option<usize> {
    if s.is_keyword(Some(i), b"default") {
        s.next_non_whitespace(i)
            .filter(|&n| s.is_any_punct(Some(n), &[b":", b";"]))
    } else {
        case_colon(s, i)
    }
}

/// A switch, match or enum being walked.
struct Level {
    is_switch: bool,
    is_alternative: bool,
    has_default: bool,
    braces: i32,
}

/// The case and default keywords of each switch. None when PHP-CS-Fixer's
/// analyzer gives up on the file.
fn find_labels(s: &Stream) -> Option<Vec<usize>> {
    let mut labels = Vec::new();
    let mut stack: Vec<Level> = Vec::new();
    for i in 0..s.len() {
        let is_switch = s.is_keyword(Some(i), b"switch");
        if is_switch || s.is_any_keyword(Some(i), &[b"match", b"enum"]) {
            let mut body = None;
            if !s.is_keyword(Some(i), b"enum") {
                let open = s
                    .next_meaningful(i)
                    .filter(|&n| s.is_punct(Some(n), b"("))?;
                body = s.next_meaningful(s.match_forward(open)?);
            }
            stack.push(Level {
                is_switch,
                is_alternative: is_switch && s.is_punct(body, b":"),
                has_default: false,
                braces: 0,
            });
            continue;
        }
        let Some(top) = stack.last_mut() else {
            continue;
        };
        if s.is_punct(Some(i), b"{") && opens_block(s, i) {
            top.braces += 1;
        } else if s.is_punct(Some(i), b"}")
            && s.match_backward(i).is_some_and(|o| opens_block(s, o))
        {
            top.braces -= 1;
            if top.braces == 0 && !top.is_alternative {
                stack.pop();
            }
        } else if s.is_keyword(Some(i), b"endswitch") {
            if !top.is_alternative || top.braces != 0 {
                return None;
            }
            stack.pop();
        } else if top.is_switch && s.is_keyword(Some(i), b"case") {
            labels.push(i);
        } else if top.is_switch && s.is_keyword(Some(i), b"default") {
            if top.has_default {
                return None;
            }
            top.has_default = true;
            labels.push(i);
        }
    }
    Some(labels)
}

/// The "{" is not one of "$a->{...}", "${...}" or "A::{...}".
fn opens_block(s: &Stream, open: usize) -> bool {
    let is_dynamic = open > 0 && s.is_any_punct(Some(open - 1), &[b"->", b"?->"])
        || s.prev_meaningful(open)
            .is_some_and(|p| s.at(p).is(Kind::Variable, b"$"));
    let after = || {
        s.match_forward(open)
            .and_then(|close| s.next_meaningful(close))
    };
    !is_dynamic
        && !(s.is_punct(s.prev_meaningful(open), b"::")
            && after().is_some_and(|n| {
                s.kind(n) == Kind::CloseTag || s.is_any_punct(Some(n), &[b";", b"::"])
            }))
}

/// The ":" or ";" that ends the case at i, past blocks and ternaries.
pub(super) fn case_colon(s: &Stream, i: usize) -> Option<usize> {
    let mut ternaries = 0;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        if s.is_any_punct(Some(j), &[b"(", b"{"]) {
            j = s.match_forward(j)?;
        } else if s.is_punct(Some(j), b"?") {
            ternaries += i32::from(!is_nullable_type(s, j));
        } else if s.is_any_punct(Some(j), &[b":", b";"]) && !is_type_colon(s, j) {
            if ternaries == 0 {
                return Some(j);
            }
            ternaries -= 1;
        }
    }
    None
}
