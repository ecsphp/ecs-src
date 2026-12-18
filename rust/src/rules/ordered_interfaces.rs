use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts the interfaces of "implements" and of an interface's "extends".
pub struct OrderedInterfaces;

impl Fixer for OrderedInterfaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/OrderedInterfacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let is_interface_extends = s.is_keyword(Some(i), b"extends")
                && s.prev_meaningful(i)
                    .is_some_and(|name| s.is_keyword(s.prev_meaningful(name), b"interface"));
            if !is_interface_extends && !s.is_keyword(Some(i), b"implements") {
                continue;
            }
            let end = s
                .next_punct(i, &[b"{"])
                .and_then(|brace| s.prev_meaningful(brace));
            if let Some(end) = end.filter(|&end| end > i) {
                changed |= sort_interfaces(s, i + 1, end);
            }
        }
        changed
    }
}

fn sort_interfaces(s: &mut Stream, start: usize, end: usize) -> bool {
    let interfaces: Vec<Vec<Token>> = s.tokens()[start..=end]
        .split(|t| t.is(Kind::Punct, b","))
        .map(<[Token]>::to_vec)
        .collect();
    let mut sorted = interfaces.clone();
    sorted.sort_by_cached_key(|interface| sort_key(interface));
    if sorted == interfaces {
        return false;
    }
    if let Some(first) = sorted.first_mut()
        && first.first().is_some_and(|t| t.kind == Kind::Ident)
    {
        // "implements B,A"
        first.insert(0, Token::new(Kind::Whitespace, b" "));
    }
    let tokens = sorted.join(&Token::new(Kind::Punct, b","));
    s.replace_reordered(start, end, tokens)
}

/// The name in lower case, with "\" as a space.
fn sort_key(interface: &[Token]) -> Vec<u8> {
    let name = interface.iter().skip_while(|t| t.is_trivia());
    name.take_while(|t| !t.is_trivia())
        .flat_map(|t| t.value.to_ascii_lowercase())
        .map(|c| if c == b'\\' { b' ' } else { c })
        .collect()
}
