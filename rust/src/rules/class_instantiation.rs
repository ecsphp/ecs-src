use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

/// Adds the missing parentheses of "new Foo" -> "new Foo()". Anonymous classes
/// stay.
pub struct ClassInstantiation;

impl Fixer for ClassInstantiation {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClassInstantiationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Classes/ClassInstantiationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut open_strings = 0;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let part = s.at(i).part;
            open_strings += usize::from(part == Part::Head);
            open_strings -= usize::from(part == Part::Tail).min(open_strings);
            if open_strings > 0 {
                continue;
            }
            if s.is_keyword(Some(i), b"new")
                && let Some(end) = class_end(s, i)
                && !s.is_punct(Some(end), b"(")
                && let Some(last) = s.prev_meaningful(end).filter(|&last| last > i)
            {
                let parentheses =
                    vec![Token::new(Kind::Punct, b"("), Token::new(Kind::Punct, b")")];
                s.insert_slice_at(last + 1, parentheses);
                changed = true;
            }
        }
        changed
    }
}

/// The first token after the class of the "new" at i; None for an anonymous class.
fn class_end(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i + 1;
    while j < s.len() {
        let t = s.at(j);
        match t.kind {
            Kind::Ident | Kind::Variable => {}
            Kind::Keyword if s.is_keyword(Some(j), b"static") => {}
            Kind::Keyword if s.is_any_keyword(Some(j), &[b"class", b"readonly"]) => return None,
            Kind::AttributeStart => return None,
            Kind::Punct => match t.value.as_slice() {
                b"\\" | b"$" | b"->" | b"?->" | b"::" => {}
                b"[" | b"{" => j = s.match_forward(j)?,
                _ => return Some(j),
            },
            _ if t.is_trivia() => {}
            _ => return Some(j),
        }
        j += 1;
    }
    None
}
