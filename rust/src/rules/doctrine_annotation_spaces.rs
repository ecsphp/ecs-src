use crate::doctrine::{Token, Type, annotation_end, edit_annotations};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Fixes the space around parentheses, commas and assignments in Doctrine
/// annotations.
pub struct DoctrineAnnotationSpaces;

impl Fixer for DoctrineAnnotationSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}DoctrineAnnotation/DoctrineAnnotationSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations(s, |tokens| {
            trim_parentheses(tokens);
            space_commas(tokens);
            space_assignments(tokens);
        })
    }
}

fn clear_space(t: &mut Token) {
    if t.is_space() {
        t.content.clear();
    }
}

fn trim_parentheses(tokens: &mut [Token]) {
    let mut end = None;
    for i in 0..tokens.len() {
        if end.is_some_and(|end| i > end) {
            end = None;
            continue;
        }
        if end.is_none() {
            if tokens[i].kind == Type::At {
                end = annotation_end(tokens, i);
            }
            continue;
        }
        let inner = match tokens[i].kind {
            Type::OpenParen => {
                clear_space(&mut tokens[i - 1]);
                i + 1
            }
            Type::CloseParen => i - 1,
            _ => continue,
        };
        if let Some(t) = tokens.get_mut(inner).filter(|t| !t.has_newline()) {
            clear_space(t);
        }
    }
}

/// Like PHP-CS-Fixer, misses commas at the end when it adds blanks before them.
fn space_commas(tokens: &mut Vec<Token>) {
    let mut end = None;
    let mut i = 0;
    while i < tokens.len() {
        if end.is_none() {
            if tokens[i].kind == Type::At {
                end = annotation_end(tokens, i);
            }
        } else if end == Some(i) {
            end = None;
        } else if tokens[i].kind == Type::Comma {
            clear_space(&mut tokens[i - 1]);
            let is_spaced = |t: &Token| {
                t.content
                    .first()
                    .is_some_and(|c| c.is_ascii_whitespace() || *c == 0x0b)
            };
            if tokens.get(i + 1).is_some_and(|t| !is_spaced(t)) {
                tokens.insert(i + 1, Token::space(b" "));
            }
        }
        i += 1;
    }
}

/// "@Foo(a=1, {b = 2})"
fn space_assignments(tokens: &mut Vec<Token>) {
    let mut scopes = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let kind = tokens[i].kind;
        if scopes.last() == Some(&kind) {
            scopes.pop();
        } else if kind == Type::At {
            scopes.push(Type::CloseParen);
        } else if kind == Type::OpenCurly {
            scopes.push(Type::CloseCurly);
        } else if scopes.last() == Some(&Type::CloseParen) && kind == Type::Equals {
            if let Some(t) = tokens.get_mut(i + 1) {
                clear_space(t);
            }
            clear_space(&mut tokens[i - 1]);
        } else if scopes.last() == Some(&Type::CloseCurly)
            && matches!(kind, Type::Equals | Type::Colon)
        {
            if i + 1 < tokens.len() {
                set_space(tokens, i + 1, i + 1);
            }
            i += usize::from(set_space(tokens, i - 1, i));
        }
        i += 1;
    }
}

/// Makes the token at i one blank, or adds one at the index new. Returns
/// whether it added one.
fn set_space(tokens: &mut Vec<Token>, i: usize, new: usize) -> bool {
    if tokens[i].is_space() {
        tokens[i].content = b" ".to_vec();
        return false;
    }
    tokens.insert(new, Token::space(b" "));
    true
}
