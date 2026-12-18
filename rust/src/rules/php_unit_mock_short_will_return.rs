use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{is_own_call, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses the short form: "will($this->returnValue(1))" -> "willReturn(1)".
pub struct PhpUnitMockShortWillReturn;

impl Fixer for PhpUnitMockShortWillReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitMockShortWillReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitMockShortWillReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for i in open..close {
                changed |= s.is_any_punct(Some(i), &[b"->", b"?->"]) && shorten(s, i).is_some();
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

fn shorten(s: &mut Stream, operator: usize) -> Option<()> {
    let will = s.next_meaningful(operator).filter(|&will| {
        s.kind(will) == Kind::Ident && s.at(will).value.eq_ignore_ascii_case(b"will")
    })?;
    let will_open = s
        .next_meaningful(will)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let object = s.next_meaningful(will_open)?;
    let operator = s.next_meaningful(object)?;
    let method = s
        .next_meaningful(operator)
        .filter(|&method| is_own_call(s, method))?;
    let name = short_name(&s.at(method).value)?;
    let open = s.next_meaningful(method)?;
    let close = s.match_forward(open)?;
    // "$this->returnValue(...)" is a closure
    let first = s.next_meaningful(open)?;
    if s.is_punct(Some(first), b"...") && s.next_meaningful(first) == Some(close) {
        return None;
    }
    s.set_value(will, name);
    for i in [object, operator, method, open, close] {
        s.clear_and_merge_space(i);
    }
    if let Some(comma) = s
        .next_meaningful(close)
        .filter(|&comma| s.is_punct(Some(comma), b","))
    {
        s.clear_and_merge_space(comma);
    }
    Some(())
}

fn short_name(name: &[u8]) -> Option<&'static [u8]> {
    match name.to_ascii_lowercase().as_slice() {
        b"returnargument" => Some(b"willReturnArgument"),
        b"returncallback" => Some(b"willReturnCallback"),
        b"returnself" => Some(b"willReturnSelf"),
        b"returnvalue" => Some(b"willReturn"),
        b"returnvaluemap" => Some(b"willReturnMap"),
        _ => None,
    }
}
