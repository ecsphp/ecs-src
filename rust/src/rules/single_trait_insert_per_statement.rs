use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Splits a trait use: "use A, B;" -> "use A;use B;".
pub struct SingleTraitInsertPerStatement;

impl Fixer for SingleTraitInsertPerStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\SingleTraitInsertPerStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/SingleTraitInsertPerStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        36
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"use") || !s.in_class_like_body(i) {
                continue;
            }
            for comma in commas(s, i).into_iter().rev() {
                split_at(s, i, comma);
                changed = true;
            }
        }
        changed
    }
}

/// Each "," of the use at i; none when it has a "{".
fn commas(s: &Stream, i: usize) -> Vec<usize> {
    let mut commas = Vec::new();
    for k in i..s.len() {
        if s.is_punct(Some(k), b",") {
            commas.push(k);
        } else if s.is_punct(Some(k), b";") {
            return commas;
        } else if s.is_punct(Some(k), b"{") {
            break;
        }
    }
    Vec::new()
}

/// Ends the use at i at the comma and starts a new one at the next name. On a
/// new line, that one gets the whitespace before the first use.
fn split_at(s: &mut Stream, i: usize, comma: usize) {
    let Some(mut next) = s.next_meaningful(comma) else {
        return;
    };
    let mut inserts = vec![
        Token::new(Kind::Keyword, b"use"),
        Token::new(Kind::Whitespace, b" "),
    ];
    if s.kind(next - 1) == Kind::Whitespace {
        // PHP-CS-Fixer copies the token before the use even when it is a "{"
        if s.at(next - 1).has_newline() && i > 0 && s.kind(i - 1) == Kind::Whitespace {
            inserts.insert(0, s.at(i - 1).clone());
        }
        next -= 1;
        s.remove_at(next);
    }
    s.set_value(comma, b";".to_vec());
    s.insert_slice_at(next, inserts);
}
