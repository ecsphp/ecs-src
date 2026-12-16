use crate::class_like::{MemberKind, body_open, members_until};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::has_modifier;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes "final" from the methods of final classes and enums, and from
/// private ones.
pub struct NoUnneededFinalMethod;

impl Fixer for NoUnneededFinalMethod {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\NoUnneededFinalMethodFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/NoUnneededFinalMethodFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_class_or_enum = |i: &usize| s.is_any_keyword(Some(*i), &[b"class", b"enum"]);
        if !(0..s.len()).any(|i| is_class_or_enum(&i)) {
            return false;
        }
        let mut finals: Vec<usize> = (0..s.len())
            .filter(|&i| s.is_class_like(i))
            .flat_map(|class| unneeded_finals(s, class))
            .collect();
        finals.sort_unstable();
        for &i in finals.iter().rev() {
            if s.tokens()
                .get(i + 1)
                .is_some_and(|t| t.kind == Kind::Whitespace)
            {
                s.remove_at(i + 1);
            }
            s.remove_at(i);
        }
        !finals.is_empty()
    }
}

fn unneeded_finals(s: &Stream, class: usize) -> Vec<usize> {
    let Some(open) = body_open(s, class) else {
        return Vec::new();
    };
    let is_final_class = s.is_keyword(Some(class), b"enum") || has_modifier(s, class, b"final");
    let mut finals = Vec::new();
    // a sniff can leave the last "}\n" as one token, then nothing matches
    let close = s.match_forward(open).unwrap_or(s.len());
    for method in members_until(s, open, close) {
        if method.kind != MemberKind::Method {
            continue;
        }
        let (mut final_at, mut is_private) = (None, false);
        let mut before = s.prev_meaningful(method.index);
        while let Some(i) = before.filter(|_| {
            const MODIFIERS: &[&[u8]] = &[
                b"public",
                b"protected",
                b"private",
                b"final",
                b"abstract",
                b"static",
            ];
            s.is_any_keyword(before, MODIFIERS)
        }) {
            is_private |= s.is_keyword(before, b"private");
            if s.is_keyword(before, b"final") {
                final_at = before;
            }
            before = s.prev_meaningful(i);
        }
        let is_constructor = s
            .next_meaningful(method.index)
            .is_some_and(|name| s.at(name).value.eq_ignore_ascii_case(b"__construct"));
        if is_final_class || (is_private && !is_constructor) {
            finals.extend(final_at);
        }
    }
    finals
}
