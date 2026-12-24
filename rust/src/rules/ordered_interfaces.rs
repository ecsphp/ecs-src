use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts the interfaces of "implements" and of an interface's "extends".
#[derive(Clone, Copy, Default)]
pub struct OrderedInterfaces {
    /// By the length of the name, not by the alphabet.
    pub length: bool,
    pub descend: bool,
    pub case_sensitive: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(order) = options.get("order").and_then(Value::as_str) {
            f.length = order == "length";
        }
        if let Some(direction) = options.get("direction").and_then(Value::as_str) {
            f.descend = direction == "descend";
        }
        if let Some(v) = options.get("case_sensitive").and_then(Value::as_bool) {
            f.case_sensitive = v;
        }
        Some(Box::new(f))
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
                changed |= self.sort_interfaces(s, i + 1, end);
            }
        }
        changed
    }
}

impl OrderedInterfaces {
    fn sort_interfaces(&self, s: &mut Stream, start: usize, end: usize) -> bool {
        let interfaces: Vec<Vec<Token>> = s.tokens()[start..=end]
            .split(|t| t.is(Kind::Punct, b","))
            .map(<[Token]>::to_vec)
            .collect();
        let mut keyed: Vec<(Vec<u8>, usize)> = interfaces
            .iter()
            .enumerate()
            .map(|(i, interface)| (sort_key(interface, self.length || self.case_sensitive), i))
            .collect();
        keyed.sort_by(|(a, _), (b, _)| {
            let order = if self.length {
                a.len().cmp(&b.len())
            } else {
                a.cmp(b)
            };
            if self.descend { order.reverse() } else { order }
        });
        if keyed.iter().enumerate().all(|(place, &(_, i))| place == i) {
            return false;
        }
        let mut sorted: Vec<Vec<Token>> =
            keyed.iter().map(|&(_, i)| interfaces[i].clone()).collect();
        if let Some(first) = sorted.first_mut()
            && first.first().is_some_and(|t| t.kind == Kind::Ident)
        {
            // "implements B,A"
            first.insert(0, Token::new(Kind::Whitespace, b" "));
        }
        let tokens = sorted.join(&Token::new(Kind::Punct, b","));
        s.replace_reordered(start, end, tokens)
    }
}

/// The name, in lower case unless as written, with "\" as a space.
fn sort_key(interface: &[Token], as_written: bool) -> Vec<u8> {
    let name = interface.iter().skip_while(|t| t.is_trivia());
    name.take_while(|t| !t.is_trivia())
        .flat_map(|t| t.value.iter().copied())
        .map(|c| if c == b'\\' { b' ' } else { c })
        .map(|c| {
            if as_written {
                c
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect()
}
