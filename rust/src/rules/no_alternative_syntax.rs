use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Replaces alternative syntax with braces: "if (x): ... endif;" -> "if (x) { ... }".
pub struct NoAlternativeSyntax;

impl Fixer for NoAlternativeSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoAlternativeSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoAlternativeSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        42
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::Keyword {
                continue;
            }
            changed |= match s.at(i).value.to_ascii_lowercase().as_slice() {
                b"elseif" => fix_else(s, i, b"elseif"),
                b"else" => fix_else(s, i, b"else"),
                b"if" | b"foreach" | b"while" | b"for" | b"switch" | b"declare" => fix_open(s, i),
                b"endif" | b"endforeach" | b"endwhile" | b"endfor" | b"endswitch"
                | b"enddeclare" => fix_close(s, i),
                _ => false,
            };
        }
        changed
    }
}

fn space() -> Token {
    Token::new(Kind::Whitespace, b" ")
}

fn lacks_space(s: &Stream, i: usize) -> bool {
    i < s.len() && s.kind(i) != Kind::Whitespace
}

fn colon_after(s: &Stream, i: usize) -> Option<usize> {
    s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b":"))
}

fn brace_for_colon(s: &mut Stream, colon: usize, space_before: bool) {
    let mut items = Vec::new();
    if space_before {
        items.push(space());
    }
    items.push(Token::new(Kind::Punct, b"{"));
    if lacks_space(s, colon + 1) {
        items.push(space());
    }
    s.replace_range(colon, colon, items);
}

/// "else:" -> "} else {"
fn fix_else(s: &mut Stream, i: usize, word: &[u8]) -> bool {
    let condition_end = s
        .next_meaningful(i)
        .filter(|&n| word == b"elseif" && s.is_punct(Some(n), b"("))
        .and_then(|open| s.match_forward(open))
        .unwrap_or(i);
    let Some(colon) = colon_after(s, condition_end) else {
        return false;
    };
    let mut items = vec![
        Token::new(Kind::Punct, b"}"),
        space(),
        Token::new(Kind::Keyword, word),
    ];
    if lacks_space(s, i + 1) {
        items.push(space());
    }
    // the colon comes after i, so it goes first
    brace_for_colon(s, colon, false);
    s.replace_range(i, i, items);
    true
}

fn fix_open(s: &mut Stream, i: usize) -> bool {
    let colon = (i + 1..s.len())
        .find(|&j| s.is_punct(Some(j), b"("))
        .and_then(|open| s.match_forward(open))
        .and_then(|close| colon_after(s, close));
    let Some(colon) = colon else {
        return false;
    };
    let space_before = lacks_space(s, colon - 1);
    brace_for_colon(s, colon, space_before);
    true
}

fn fix_close(s: &mut Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    s.set(i, Token::new(Kind::Punct, b"}"));
    if let Some(n) = next
        && s.is_punct(next, b";")
    {
        s.remove_at(n);
    }
    true
}
