use crate::calls::space;
use crate::class_like::{MemberKind, body_members, body_open};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Renames __sleep() and __wakeup() to __serialize() and __unserialize().
pub struct ModernSerializationMethods;

impl Fixer for ModernSerializationMethods {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\ModernSerializationMethodsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/ModernSerializationMethodsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"__sleep", b"__wakeup"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut renamed = Vec::new();
        for class in (0..s.len()).filter(|&i| s.is_class_like(i)) {
            let Some(open) = body_open(s, class) else {
                continue;
            };
            let names: Vec<usize> = body_members(s, open)
                .iter()
                .filter(|member| member.kind == MemberKind::Method)
                .filter_map(|method| s.next_meaningful(method.index))
                .collect();
            let find = |name: &[u8]| names.iter().rfind(|&&i| s.at(i).value == name);
            for (old, new) in [
                (&b"__sleep"[..], &b"__serialize"[..]),
                (b"__wakeup", b"__unserialize"),
            ] {
                if let Some(&name) = find(old).filter(|_| find(new).is_none()) {
                    renamed.push((name, new));
                }
            }
        }
        renamed.sort_unstable();
        for &(name, new) in renamed.iter().rev() {
            s.set_value(name, new);
            if new == b"__unserialize"
                && let Some(open) = s.next_punct(name, &[b"("])
            {
                s.insert_slice_at(
                    open + 1,
                    vec![
                        Token::new(Kind::Keyword, b"array"),
                        space(),
                        Token::new(Kind::Variable, b"$data"),
                    ],
                );
            }
        }
        !renamed.is_empty()
    }
}
