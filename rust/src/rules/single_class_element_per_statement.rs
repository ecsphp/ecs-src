use super::single_import_per_statement::trim;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Splits a list of properties or constants: "public $a, $b;" -> "public $a; public $b;", one per line.
#[derive(Clone, Copy)]
pub struct SingleClassElementPerStatement {
    pub constants: bool,
    pub properties: bool,
}

impl Default for SingleClassElementPerStatement {
    fn default() -> Self {
        SingleClassElementPerStatement {
            constants: true,
            properties: true,
        }
    }
}

impl Fixer for SingleClassElementPerStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/SingleClassElementPerStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        56
    }

    /// "elements": the members to split, of "const" and "property".
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(elements) = options.get("elements") {
            let has = |kind: &str| {
                let list = elements.as_array();
                list.is_none_or(|list| list.iter().any(|e| e.as_str() == Some(kind)))
            };
            f.constants = has("const");
            f.properties = has("property");
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let is_body = s.is_punct(Some(i), b"{")
                && s.brace_owner(i).is_some_and(|owner| s.is_class_like(owner));
            if is_body {
                for member in member_starts(s, i).into_iter().rev() {
                    changed |= self.split(s, member);
                }
            }
        }
        changed
    }
}

/// The first token of each member of the body, after its attributes.
fn member_starts(s: &Stream, open: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    let close = s.match_forward(open).unwrap_or(open);
    let mut is_start = true;
    let mut k = open + 1;
    while k < close {
        if s.kind(k) == Kind::AttributeStart {
            k = s.attribute_end(k).unwrap_or(k);
        } else if !s.at(k).is_trivia() {
            if is_start {
                starts.push(k);
            }
            is_start = s.is_any_punct(Some(k), &[b"{", b";"]);
            k = s.match_forward(k).unwrap_or(k);
        }
        k += 1;
    }
    starts
}

impl SingleClassElementPerStatement {
    fn split(&self, s: &mut Stream, member: usize) -> bool {
        let mut keyword = member;
        while s.is_property_modifier(keyword)
            || s.is_any_keyword(Some(keyword), &[b"abstract", b"final"])
        {
            let Some(next) = s.next_non_whitespace(keyword) else {
                return false;
            };
            keyword = next;
        }
        let is_const = s.is_keyword(Some(keyword), b"const");
        if s.kind(keyword) == Kind::Keyword && !is_const {
            return false;
        }
        if !(if is_const {
            self.constants
        } else {
            self.properties
        }) {
            return false;
        }
        // the commas and the end of the list, outside of brackets
        let mut ends = Vec::new();
        let mut first = None;
        let mut k = member;
        loop {
            if first.is_none() {
                if is_const && s.is_punct(Some(k), b"=") {
                    first = s.prev_meaningful(k);
                } else if !is_const && s.kind(k) == Kind::Variable {
                    first = Some(k);
                }
            }
            if s.is_punct(Some(k), b";") {
                ends.push(k);
                break;
            }
            if first.is_some() && s.is_punct(Some(k), b",") {
                ends.push(k);
            }
            // "}" ends the class, "{" opens the hooks of a property
            if s.is_any_punct(Some(k), &[b"}", b"{"]) {
                return false;
            }
            k = s.match_forward(k).unwrap_or(k) + 1;
            if k >= s.len() {
                return false;
            }
        }
        let Some(first) = first.filter(|_| ends.len() > 1) else {
            return false;
        };
        let line_break = division(s, member);
        let mut out = Vec::new();
        let mut start = first;
        for end in ends {
            if start != first && !line_break.is_empty() {
                out.push(Token::new(Kind::Whitespace, line_break.clone()));
            }
            out.extend_from_slice(&s.tokens()[member..first]);
            out.extend_from_slice(trim(&s.tokens()[start..end]));
            out.push(Token::new(Kind::Punct, b";"));
            start = end + 1;
        }
        s.replace_range(member, k, out);
        true
    }
}

/// What separates the new statements: the whitespace before the first one, with
/// one line break at most.
fn division(s: &Stream, member: usize) -> Vec<u8> {
    let mut first = member;
    while let Some(p) = s.prev_non_whitespace(first)
        && let Some(start) = s.attribute_start_of(p)
    {
        first = start;
    }
    if first == 0 || s.kind(first - 1) != Kind::Whitespace {
        return Vec::new();
    }
    let v = s.at(first - 1).value.as_slice();
    let Some(line) = v.iter().position(|&c| c == b'\n') else {
        return v.to_vec();
    };
    let is_crlf = line > 0 && v[line - 1] == b'\r';
    let indent = v.iter().rposition(|&c| c == b'\n').map_or(0, |p| p + 1);
    [if is_crlf { &b"\r\n"[..] } else { b"\n" }, &v[indent..]].concat()
}
