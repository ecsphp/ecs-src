use super::statement_indentation::alternative_end;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds the braces of a control structure: "if ($a) echo 1;" -> "if ($a) { echo 1; }".
pub struct ControlStructureBraces;

impl Fixer for ControlStructureBraces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\ControlStructureBracesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/ControlStructureBracesFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !is_control(s, i) || names_constant(s, i) {
                continue;
            }
            if s.is_keyword(Some(i), b"else") && s.is_keyword(s.next_meaningful(i), b"if") {
                continue;
            }
            let header_end = header_end(s, i);
            let Some(body) = s.next_meaningful(header_end) else {
                continue;
            };
            if s.is_any_punct(Some(body), &[b";", b"{", b":"]) || s.kind(body) == Kind::CloseTag {
                continue;
            }
            let is_alternative = s.is_any_keyword(Some(body), ALTERNATIVES)
                && s.is_punct(s.next_meaningful(self::header_end(s, body)), b":");
            let end = if is_alternative {
                alternative_end(s, body).map(|end| {
                    s.next_meaningful(end)
                        .filter(|&n| s.is_punct(Some(n), b";"))
                        .unwrap_or(end)
                })
            } else {
                statement_end(s, header_end)
            };
            let Some(end) = end else {
                continue;
            };
            let mut closing = vec![
                Token::new(Kind::Whitespace, b" "),
                Token::new(Kind::Punct, b"}"),
            ];
            if !s.is_any_punct(Some(end), &[b";", b"}"]) {
                closing.insert(0, Token::new(Kind::Punct, b";"));
            }
            s.insert_slice_at(end + 1, closing);
            let opening = vec![
                Token::new(Kind::Whitespace, b" "),
                Token::new(Kind::Punct, b"{"),
            ];
            s.insert_slice_at(header_end + 1, opening);
            changed = true;
        }
        changed
    }
}

#[rustfmt::skip]
const CONTROLS: &[&[u8]] = &[
    b"declare", b"do", b"else", b"elseif", b"finally", b"for",
    b"foreach", b"if", b"while", b"try", b"catch", b"switch",
];

const ALTERNATIVES: &[&[u8]] = &[b"if", b"for", b"foreach", b"switch", b"while"];

fn is_control(s: &Stream, i: usize) -> bool {
    s.is_any_keyword(Some(i), CONTROLS)
}

/// "const IF = 1" and "const string IF = 1"
fn names_constant(s: &Stream, i: usize) -> bool {
    let mut prev = s.prev_non_whitespace(i);
    while let Some(p) = prev {
        if s.is_keyword(Some(p), b"const") {
            return true;
        }
        let is_type = matches!(s.kind(p), Kind::Ident | Kind::Keyword)
            || s.is_any_punct(Some(p), &[b"?", b"|", b"\\"]);
        if !is_type {
            return false;
        }
        prev = s.prev_non_whitespace(p);
    }
    false
}

/// The ")" of the condition, or the keyword itself when it has none.
fn header_end(s: &Stream, i: usize) -> usize {
    if s.is_any_keyword(Some(i), &[b"do", b"else", b"finally", b"try"]) {
        return i;
    }
    s.next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))
        .and_then(|open| s.match_forward(open))
        .unwrap_or(i)
}

/// The last token of the statement after the header.
fn statement_end(s: &Stream, header_end: usize) -> Option<usize> {
    let body = s.next_meaningful(header_end)?;
    if s.is_punct(Some(body), b"{") {
        return s.match_forward(body);
    }
    if is_control(s, body) {
        return control_end(s, body);
    }
    let mut i = header_end;
    while i + 1 < s.len() {
        i += 1;
        if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i)?;
        } else if s.is_punct(Some(i), b";") {
            return Some(i);
        } else if s.kind(i) == Kind::CloseTag {
            return s.prev_non_whitespace(i);
        } else if s.is_any_keyword(
            Some(i),
            &[
                b"endif",
                b"endwhile",
                b"endfor",
                b"endforeach",
                b"endswitch",
                b"enddeclare",
            ],
        ) {
            return None;
        }
    }
    None
}

/// The end of the control structure at i with all that continues it.
fn control_end(s: &Stream, i: usize) -> Option<usize> {
    let mut end = statement_end(s, header_end(s, i))?;
    let (continues, last): (&[&[u8]], &[u8]) = if s.is_keyword(Some(i), b"if") {
        (&[b"else", b"elseif"], b"else")
    } else if s.is_keyword(Some(i), b"try") {
        (&[b"catch", b"finally"], b"finally")
    } else if s.is_keyword(Some(i), b"do") {
        (&[b"while"], b"while")
    } else {
        return Some(end);
    };
    while let Some(next) = s
        .next_meaningful(end)
        .filter(|&n| s.is_any_keyword(Some(n), continues))
    {
        end = statement_end(s, header_end(s, next))?;
        if s.is_keyword(Some(next), last) {
            break;
        }
    }
    Some(end)
}
