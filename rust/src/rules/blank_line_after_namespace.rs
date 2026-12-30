use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ensures one blank line after "namespace X;".
pub struct BlankLineAfterNamespace;

impl Fixer for BlankLineAfterNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\BlankLineAfterNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/BlankLineAfterNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"namespace")
                && !s.is_member_name(i)
                && !s.is_punct(s.next_non_whitespace(i), b"\\")
            {
                changed |= separate(s, i);
            }
        }
        changed
    }
}

fn separate(s: &mut Stream, namespace: usize) -> bool {
    let end = (namespace + 1..s.len())
        .find(|&j| s.is_any_punct(Some(j), &[b"{", b";"]) || s.kind(j) == Kind::CloseTag);
    // "namespace X { }" has no ";"
    let Some(semicolon) = end.filter(|&j| s.is_punct(Some(j), b";")) else {
        return false;
    };
    let after = after_comments(s, semicolon);
    let is_last = after + 1 == s.len();
    if is_last || s.kind(after + 1) != Kind::Whitespace {
        let v: &[u8] = if is_last { b"\n" } else { b"\n\n" };
        s.insert_at(after + 1, Token::new(Kind::Whitespace, v));
        return true;
    }
    let v = &s.at(after + 1).value;
    let indent = match v.iter().rposition(|c| matches!(c, b'\n' | b'\r')) {
        Some(br) if v[br + 1..].iter().all(|&c| c == b' ') => &v[br + 1..],
        _ => b"",
    };
    let breaks: &[u8] = if after + 2 == s.len() { b"\n" } else { b"\n\n" };
    let want = [breaks, indent].concat();
    if *v == want[..] {
        return false;
    }
    s.set_value(after + 1, want);
    true
}

/// The last comment on the line of the ";", or the ";" itself.
fn after_comments(s: &Stream, semicolon: usize) -> usize {
    let mut last = semicolon;
    while last + 1 < s.len() {
        let comment = if s.is_inline_space(last + 1) {
            last + 2
        } else {
            last + 1
        };
        if comment >= s.len() || !s.at(comment).is_comment() {
            break;
        }
        last = comment;
    }
    last
}
