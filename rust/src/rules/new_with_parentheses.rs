use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds the missing parentheses of an instantiation: "new Foo" -> "new Foo()".
pub struct NewWithParentheses;

impl Fixer for NewWithParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NewWithParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        38
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"new")
                && let Some(end) = s
                    .next_non_whitespace(i)
                    .and_then(|class| class_end(s, class))
                && !s.is_punct(s.next_non_whitespace(end - 1), b"(")
            {
                s.insert_slice_at(
                    end,
                    vec![Token::new(Kind::Punct, b"("), Token::new(Kind::Punct, b")")],
                );
                changed = true;
            }
        }
        changed
    }
}

/// Index after the class reference at i; None for "new (expr)".
fn class_end(s: &Stream, i: usize) -> Option<usize> {
    if s.is_keyword(Some(i), b"class") {
        return Some(i + 1);
    }
    if s.kind(i) == Kind::Variable {
        return Some(member_chain_end(s, i + 1, &[b"->", b"?->", b"::"]));
    }
    let name_len = (i..s.len()).take_while(|&k| is_name_part(s, k)).count();
    (name_len > 0).then(|| member_chain_end(s, i + name_len, &[b"::"]))
}

fn is_name_part(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        || s.is_punct(Some(i), b"\\")
        || [&b"self"[..], b"parent", b"static"]
            .iter()
            .any(|word| s.is_keyword(Some(i), word))
}

/// Index after the members and "[...]" that start at k: "->prop", "::$name".
fn member_chain_end(s: &Stream, mut k: usize, operators: &[&[u8]]) -> usize {
    while k < s.len() {
        let end = if s.is_punct(Some(k), b"[") {
            s.match_forward(k)
        } else if operators.iter().any(|op| s.is_punct(Some(k), op)) {
            s.next_non_whitespace(k)
                .filter(|&m| matches!(s.kind(m), Kind::Ident | Kind::Variable))
        } else {
            None
        };
        let Some(end) = end else {
            break;
        };
        k = end + 1;
    }
    k
}
