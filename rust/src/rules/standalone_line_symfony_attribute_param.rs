use crate::array_items::newline_items;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts each argument of a Symfony attribute on its own line.
pub struct StandaloneLineSymfonyAttributeParam;

const ATTRIBUTES: &[&[u8]] = &[
    b"AsCommand",
    b"Route",
    b"Autowire",
    b"AutowireIterator",
    b"AutowireLocator",
    b"AsAlias",
    b"AsDecorator",
    b"AsTaggedItem",
    b"When",
    b"AsEventListener",
    b"AsMessageHandler",
    b"AsController",
    b"MapRequestPayload",
    b"MapQueryParameter",
    b"MapQueryString",
    b"MapEntity",
    b"IsGranted",
];

impl Fixer for StandaloneLineSymfonyAttributeParam {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLineSymfonyAttributeParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/StandaloneLineSymfonyAttributeParamFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::AttributeStart {
                continue;
            }
            let Some(open) = s
                .next_punct(i, &[b"("])
                .filter(|&open| s.attribute_end(i).is_some_and(|end| open < end))
            else {
                continue;
            };
            let Some(name) = s
                .prev_meaningful(open)
                .filter(|&name| s.kind(name) == Kind::Ident)
                .map(|name| s.at(name).value.clone())
                .filter(|name| ATTRIBUTES.contains(&&name[..]))
            else {
                continue;
            };
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            if s.next_meaningful(open) == Some(close) {
                continue;
            }
            // AsCommand always breaks, the others with 2 or more arguments
            if &name[..] != b"AsCommand" && argument_count(s, open, close) < 2 {
                continue;
            }
            changed |= newline_items(s, open, close, true);
        }
        changed
    }
}

/// Like the fixer's countArguments(): "{" does not nest.
fn argument_count(s: &Stream, open: usize, close: usize) -> usize {
    let mut count = 1;
    let mut depth = 0;
    for i in open + 1..close {
        match &s.at(i).value[..] {
            b"(" | b"[" | b"#[" => depth += 1,
            b")" | b"]" => depth -= 1,
            b"," if depth == 0 => count += 1,
            _ => {}
        }
    }
    count
}
