use crate::calls::arguments;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::test_bodies;
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces getMock() with createMock() and createPartialMock().
#[derive(Clone, Default)]
pub struct PhpUnitMock {
    /// The PHPUnit version, "" for the newest
    pub target: String,
}

/// The PHPUnit version candidate is at least the version target.
pub(super) fn target_fulfills(candidate: &str, target: &str) -> bool {
    fn version(v: &str) -> (u64, u64) {
        let number = |part: &str| {
            let digits = part.bytes().take_while(u8::is_ascii_digit);
            digits.fold(0u64, |n, c| {
                n.wrapping_mul(10).wrapping_add(u64::from(c - b'0'))
            })
        };
        let (major, minor) = v.split_once('.').unwrap_or((v, ""));
        (number(major), number(minor))
    }
    candidate.is_empty() || candidate == "newest" || version(candidate) >= version(target)
}

impl Fixer for PhpUnitMock {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitMockFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitMockFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(target) = options.get("target").and_then(Value::as_str) {
            f.target = target.to_string();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let fix_partial = target_fulfills(&self.target, "5.5");
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for i in open..close {
                let Some(name) = s
                    .next_meaningful(i)
                    .filter(|_| s.is_any_punct(Some(i), &[b"->", b"?->"]))
                    .filter(|&name| s.kind(name) == Kind::Ident)
                else {
                    continue;
                };
                if let Some(new) = new_name(s, name, fix_partial) {
                    s.set_value(name, new);
                    changed = true;
                }
            }
        }
        changed
    }
}

fn new_name(s: &Stream, i: usize, fix_partial: bool) -> Option<&'static [u8]> {
    let name = &s.at(i).value;
    if name.eq_ignore_ascii_case(b"getMockWithoutInvokingTheOriginalConstructor") {
        return Some(b"createMock");
    }
    if !name.eq_ignore_ascii_case(b"getMock") {
        return None;
    }
    let open = s
        .next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    match arguments(s, open, s.match_forward(open)?).len() {
        1 => Some(b"createMock"),
        2 if fix_partial => Some(b"createPartialMock"),
        _ => None,
    }
}
