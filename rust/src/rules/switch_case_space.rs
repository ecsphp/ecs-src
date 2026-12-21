use super::ternary_operator_spaces::{is_nullable_type, is_type_colon};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space before the colon of a case: "case 1 :" -> "case 1:".
pub struct SwitchCaseSpace;

impl Fixer for SwitchCaseSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\SwitchCaseSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/SwitchCaseSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"switch")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let Some(labels) = find_labels(s) else {
            return false;
        };
        let mut changed = false;
        for label in labels {
            let colon = if s.is_keyword(Some(label), b"default") {
                s.next_non_whitespace(label)
                    .filter(|&n| s.is_any_punct(Some(n), &[b":", b";"]))
            } else {
                case_colon(s, label)
            };
            let Some(colon) = colon else {
                continue;
            };
            let is_space =
                s.kind(colon - 1) == Kind::Whitespace && !s.at(colon - 1).value.is_empty();
            if is_space
                && s.prev_non_whitespace(colon)
                    .is_some_and(|p| !s.at(p).is_comment())
            {
                s.clear(colon - 1);
                changed = true;
            }
        }
        s.clear_empty_tokens();
        changed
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
