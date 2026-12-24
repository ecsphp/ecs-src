use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::through_first_break;
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_number;
use crate::phpcs::spaces_to_tabs;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts spaces after "fn" and around its arrow, one each unless set:
/// "fn($a)=>$a" -> "fn ($a) => $a". allow_multi_line keeps a line break there,
/// disallow_return_type_hint removes the return type.
#[derive(Clone, Copy)]
pub struct ArrowFunctionDeclaration {
    pub after_keyword: usize,
    pub before_arrow: usize,
    pub after_arrow: usize,
    pub allow_multi_line: bool,
    pub disallow_return_type_hint: bool,
}

impl Default for ArrowFunctionDeclaration {
    fn default() -> Self {
        ArrowFunctionDeclaration {
            after_keyword: 1,
            before_arrow: 1,
            after_arrow: 1,
            allow_multi_line: false,
            disallow_return_type_hint: false,
        }
    }
}

impl Fixer for ArrowFunctionDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/ArrowFunctionDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        // a count that is no number is the 1 of blink
        let count = |key: &str| {
            let value = options.get(key)?;
            Some(config_number(value).map_or(1, |n| n.max(0) as usize))
        };
        if let Some(n) = count("spacesCountAfterKeyword") {
            rule.after_keyword = n;
        }
        if let Some(n) = count("spacesCountBeforeArrow") {
            rule.before_arrow = n;
        }
        if let Some(n) = count("spacesCountAfterArrow") {
            rule.after_arrow = n;
        }
        if let Some(v) = options.get("allowMultiLine").and_then(Value::as_bool) {
            rule.allow_multi_line = v;
        }
        if let Some(v) = options
            .get("disallowReturnTypeHint")
            .and_then(Value::as_bool)
        {
            rule.disallow_return_type_hint = v;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let eol = line_break(s);
        for i in code_tokens(s).into_iter().rev() {
            if !s.is_keyword(Some(i), b"fn") {
                continue;
            }
            if let Some(mut arrow) = arrow_of(s, i) {
                if self.disallow_return_type_hint
                    && let Some(end) = parameters_end(s, i)
                    && s.is_punct(s.next_meaningful(end), b":")
                {
                    s.replace_range(end + 1, arrow - 1, Vec::new());
                    arrow = end + 1;
                    changed = true;
                }
                changed |= self.spaces(s, arrow, self.after_arrow, eol);
                if let Some(before) = s.prev_non_whitespace(arrow) {
                    changed |= self.spaces(s, before, self.before_arrow, eol);
                }
            }
            changed |= self.spaces(s, i, self.after_keyword, eol);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

impl ArrowFunctionDeclaration {
    /// Makes the gap after i count spaces. The line break of a line comment stays.
    fn spaces(&self, s: &mut Stream, i: usize, count: usize, eol: &[u8]) -> bool {
        let gap = match s.tokens().get(i + 1) {
            Some(t) if t.kind == Kind::Whitespace => t.value.to_vec(),
            Some(_) => Vec::new(),
            None => return false,
        };
        let mut want = Vec::new();
        if s.at(i).is_line_comment() {
            want.extend_from_slice(through_first_break(&gap));
        }
        let spaces = vec![b' '; count];
        let rest = &gap[want.len()..];
        if (self.allow_multi_line && rest.starts_with(eol)) || rest == spaces {
            return false;
        }
        want.extend(spaces_to_tabs(&spaces));
        if want == gap {
            return false;
        }
        if gap.is_empty() {
            s.insert_at(i + 1, Token::new(Kind::Whitespace, &want));
        } else if want.is_empty() {
            s.remove_at(i + 1);
        } else {
            s.set_value(i + 1, want);
        }
        true
    }
}

/// The first line break of the file, "\n" without one.
fn line_break(s: &Stream) -> &'static [u8] {
    for t in s.tokens() {
        if let Some(at) = t.value.iter().position(|c| matches!(c, b'\r' | b'\n')) {
            return match &t.value[at..] {
                [b'\n', ..] => b"\n",
                [b'\r', b'\n', ..] => b"\r\n",
                _ => b"\r",
            };
        }
    }
    b"\n"
}

/// The ")" of the parameters of the arrow function at i.
fn parameters_end(s: &Stream, i: usize) -> Option<usize> {
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    s.match_forward(open)
        .filter(|_| s.is_punct(Some(open), b"("))
}

/// The "=>" of the arrow function at i.
fn arrow_of(s: &Stream, i: usize) -> Option<usize> {
    let close = parameters_end(s, i)?;
    s.next_punct(close, &[b"=>", b";", b"{"])
        .filter(|&arrow| s.is_punct(Some(arrow), b"=>"))
}
