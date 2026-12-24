use crate::array_items::{line_indent, set_space_after, set_space_before, top_level};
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
            let open = s
                .next_punct(i, &[b"("])
                .filter(|&open| s.attribute_end(i).is_some_and(|end| open < end));
            if let Some(open) = open
                && ATTRIBUTES.contains(&s.at(open - 1).value.as_slice())
                && let Some(close) = s.match_forward(open)
            {
                changed |= break_arguments(s, i, open, close);
            }
        }
        changed
    }
}

fn break_arguments(s: &mut Stream, attribute: usize, open: usize, close: usize) -> bool {
    let commas: Vec<usize> = top_level(s, open, close)
        .filter(|&i| s.is_punct(Some(i), b","))
        .collect();
    let is_last = |i: usize| s.next_non_whitespace(i) == Some(close);
    let has_many = commas.first().is_some_and(|&comma| !is_last(comma));
    if is_last(open) || !has_many && s.at(open - 1).value != b"AsCommand" {
        return false;
    }
    let trailing = commas.last().copied().filter(|&comma| is_last(comma));
    let end = [b"\n", line_indent(s, attribute).as_slice()].concat();
    let item = [end.as_slice(), s.indent().as_bytes()].concat();
    let mut changed = set_space_before(s, close, &end);
    for comma in commas.into_iter().rev() {
        if Some(comma) != trailing {
            changed |= set_space_after(s, comma, &item);
        }
        // the line break after a line comment ends it
        if s.kind(comma - 1) == Kind::Whitespace && !s.at(comma - 2).is_line_comment() {
            s.remove_at(comma - 1);
            changed = true;
        }
    }
    changed | set_space_after(s, open, &item)
}
