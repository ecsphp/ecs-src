use crate::calls::{clear_space_next_to, find_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Turns "dirname(__FILE__)" into "__DIR__".
pub struct DirConstant;

impl Fixer for DirConstant {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\DirConstantFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/DirConstantFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"dirname")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut from = 0;
        while let Some(call) = find_call(s, b"dirname", from, s.len()) {
            let Some(close) = call.close else {
                break;
            };
            from = call.open;
            if let Some((file, comma)) = file_argument(s, call.open, close) {
                replace_call(s, call.name, call.open, close, comma);
                s.set_value(file, b"__DIR__");
                changed = true;
            }
        }
        changed
    }
}

/// "__FILE__" and the comma after it, when it is the only argument.
fn file_argument(s: &Stream, open: usize, close: usize) -> Option<(usize, Option<usize>)> {
    let file = s.next_meaningful(open)?;
    let mut end = s.next_meaningful(file)?;
    let comma = s.is_punct(Some(end), b",").then_some(end);
    if comma.is_some() {
        end = s.next_meaningful(end)?;
    }
    (end == close && s.at(file).value.eq_ignore_ascii_case(b"__FILE__")).then_some((file, comma))
}

fn replace_call(s: &mut Stream, name: usize, open: usize, close: usize, comma: Option<usize>) {
    let has_comment_after = |s: &Stream, i: usize| {
        s.next_non_whitespace(i)
            .is_some_and(|next| s.at(next).is_comment())
    };
    if let Some(slash) = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        clear_space_next_to(s, slash, true);
        s.clear(slash);
    }
    if let Some(comma) = comma {
        if !has_comment_after(s, comma) {
            clear_space_next_to(s, comma, true);
        }
        s.clear_and_merge_space(comma);
    }
    if !has_comment_after(s, close) {
        clear_space_next_to(s, close, false);
    }
    s.clear_and_merge_space(close);
    if !has_comment_after(s, open) {
        clear_space_next_to(s, open, false);
    }
    clear_space_next_to(s, open, true);
    s.clear_and_merge_space(open);
    s.clear_and_merge_space(name);
}
