use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Collapses extra asterisks of block comment delimiters: "/***" -> "/*" (doc
/// blocks keep "/**") and "***/" -> "*/".
pub struct MultilineCommentOpeningClosing;

impl Fixer for MultilineCommentOpeningClosing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\MultilineCommentOpeningClosingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/MultilineCommentOpeningClosingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.is_comment() || !t.value.starts_with(b"/*") {
                continue;
            }
            let mut v = t.value.to_vec();
            if t.kind == Kind::Comment {
                v = fix_opening(v);
            }
            v = fix_closing(v);
            if v != t.value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// preg_replace('/^\/\*{2,}(?!\/)/', '/*')
fn fix_opening(v: Vec<u8>) -> Vec<u8> {
    let stars = v[1..].iter().take_while(|&&c| c == b'*').count();
    if stars < 2 {
        return v;
    }
    if v.get(1 + stars) != Some(&b'/') {
        return [b"/*", &v[1 + stars..]].concat();
    }
    // the last star stays out of the match, as it belongs to the closing
    if stars >= 3 {
        return [b"/*", &v[stars..]].concat();
    }
    v
}

/// preg_replace('/(?<!\/)\*{2,}\/$/', '*/')
fn fix_closing(v: Vec<u8>) -> Vec<u8> {
    let Some(body) = v.strip_suffix(b"/") else {
        return v;
    };
    let stars = body.iter().rev().take_while(|&&c| c == b'*').count();
    let before = body.len() - stars;
    if stars < 2 {
        return v;
    }
    if before == 0 || v[before - 1] != b'/' {
        return [&v[..before], b"*/"].concat();
    }
    // the first star stays, as it belongs to the opening
    if stars >= 3 {
        return [&v[..before + 1], b"*/"].concat();
    }
    v
}
