use crate::class_like::{MemberKind, ModifierRole, body_members, body_open, modifier_role};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes readonly from the properties of a readonly class.
pub struct NoRedundantReadonlyProperty;

impl Fixer for NoRedundantReadonlyProperty {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\NoRedundantReadonlyPropertyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/NoRedundantReadonlyPropertyFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_keyword(Some(i), b"class") || !is_readonly(s, i) {
                continue;
            }
            let Some(open) = body_open(s, i) else {
                continue;
            };
            for member in body_members(s, open) {
                if matches!(
                    member.kind,
                    MemberKind::Property | MemberKind::PromotedProperty
                ) {
                    changed |= remove_readonly(s, member.index);
                }
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

fn is_readonly(s: &Stream, class: usize) -> bool {
    let mut prev = s.prev_meaningful(class);
    while let Some(p) = prev.filter(|_| s.is_any_keyword(prev, &[b"final", b"abstract"])) {
        prev = s.prev_meaningful(p);
    }
    s.is_keyword(prev, b"readonly")
}

fn remove_readonly(s: &mut Stream, property: usize) -> bool {
    let mut prev = s.prev_meaningful(property);
    while let Some((p, role)) = prev.and_then(|p| Some((p, modifier_role(s, p, true)?))) {
        if role == ModifierRole::Readonly {
            s.clear(p);
            if s.at(p + 1).is_trivia() && !s.at(p + 1).is_comment() {
                s.clear(p + 1);
            }
            return true;
        }
        prev = s.prev_meaningful(p);
    }
    false
}
