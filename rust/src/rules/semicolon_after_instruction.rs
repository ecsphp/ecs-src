use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ends the instruction before a closing tag with a semicolon.
pub struct SemicolonAfterInstruction;

impl Fixer for SemicolonAfterInstruction {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\SemicolonAfterInstructionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/SemicolonAfterInstructionFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (2..s.len()).rev() {
            if s.kind(i) != Kind::CloseTag {
                continue;
            }
            if let Some(prev) = s.prev_meaningful(i).filter(|&p| !is_terminated(s, p)) {
                s.insert_at(prev + 1, Token::new(Kind::Punct, b";"));
                changed = true;
            }
        }
        changed
    }
}

/// The token at i is ";", ":", a block brace or an open tag.
fn is_terminated(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    match (t.kind, t.value.as_slice()) {
        (Kind::OpenTag, v) => v != b"<?=",
        (Kind::Punct, b";" | b":") => true,
        (Kind::Punct, b"{") => !is_special_brace(s, i),
        (Kind::Punct, b"}") => s
            .match_backward(i)
            .is_none_or(|open| !is_special_brace(s, open)),
        _ => false,
    }
}

/// The "{" of "$a->{...}", "${...}", "Foo::{...}" or a group import, which are
/// custom tokens in PHP-CS-Fixer.
fn is_special_brace(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return false;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Punct => matches!(t.value.as_slice(), b"->" | b"?->" | b"::" | b"\\"),
        Kind::Variable => t.value == b"$",
        _ => false,
    }
}
