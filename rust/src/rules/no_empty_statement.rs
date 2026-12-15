use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes redundant semicolons outside parentheses: "$a = 1;;" -> "$a = 1;".
pub struct NoEmptyStatement;

impl Fixer for NoEmptyStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\NoEmptyStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/NoEmptyStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut depth = 0;
        let mut i = 0;
        while i < s.len() {
            let t = s.at(i);
            if t.kind == Kind::Punct {
                match t.value.as_slice() {
                    b"(" | b"[" => depth += 1,
                    b")" | b"]" => depth -= 1,
                    b";" if depth == 0
                        && s.prev_non_whitespace(i)
                            .is_some_and(|p| s.at(p).value == b";") =>
                    {
                        s.remove_at(i);
                        changed = true;
                        continue;
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        changed
    }
}
