use crate::calls::is_namespace_operator;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes blank lines before a namespace declaration.
pub struct NoBlankLinesBeforeNamespace;

impl Fixer for NoBlankLinesBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\NoBlankLinesBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/NoBlankLinesBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            let prev = s.at(i - 1);
            if !s.is_keyword(Some(i), b"namespace")
                || s.is_member_name(i)
                || is_namespace_operator(s, i)
                || prev.kind != Kind::Whitespace
            {
                continue;
            }
            let Some(last) = prev.value.iter().rposition(|&c| c == b'\n') else {
                continue;
            };
            let has_crlf = prev.value.windows(2).any(|v| v == b"\r\n");
            let line_break: &[u8] = if has_crlf { b"\r\n" } else { b"\n" };
            let want = [line_break, &prev.value[last + 1..]].concat();
            if prev.value != want {
                s.set_value(i - 1, want);
                changed = true;
            }
        }
        changed
    }
}
