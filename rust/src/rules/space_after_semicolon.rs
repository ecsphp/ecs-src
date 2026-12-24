use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a single space after a semicolon followed by code on the same line:
/// "$a=1;$b=2;" -> "$a=1; $b=2;".
/// With remove_in_empty_for_expressions the empty parts of a for header get no
/// space: "for (;;)".
#[derive(Clone, Copy, Default)]
pub struct SpaceAfterSemicolon {
    pub remove_in_empty_for: bool,
}

impl Fixer for SpaceAfterSemicolon {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/SpaceAfterSemicolonFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(remove) = options
            .get("remove_in_empty_for_expressions")
            .and_then(Value::as_bool)
        {
            f.remove_in_empty_for = remove;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // the ")" of the for header, by its index when the header was entered
        let mut for_end: Option<usize> = None;
        let mut i = 0;
        while i + 1 < s.len() {
            if self.remove_in_empty_for {
                if s.is_keyword(Some(i), b"for") {
                    let Some(open) = s.next_meaningful(i) else {
                        break;
                    };
                    for_end = s.match_forward(open);
                    i = open + 1;
                    continue;
                }
                if for_end == Some(i) {
                    for_end = None;
                    i += 1;
                    continue;
                }
            }
            if s.is_punct(Some(i), b";") {
                let next = s.at(i + 1);
                if next.kind != Kind::Whitespace {
                    if !next.is(Kind::Punct, b")")
                        && next.kind != Kind::InlineHtml
                        && !(self.remove_in_empty_for && next.is(Kind::Punct, b";"))
                    {
                        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                        changed = true;
                    }
                } else if for_end.is_some()
                    && (s.is_punct(Some(i + 2), b";") || for_end == Some(i + 2))
                    && !next.has_newline()
                {
                    s.set_value(i + 1, b"");
                    changed = true;
                } else if i + 2 < s.len()
                    && next.value != b" "
                    && next.value.iter().all(|c| matches!(c, b' ' | b'\t'))
                {
                    let after = s.at(i + 2);
                    if !after.is_comment() && !after.is(Kind::Punct, b")") {
                        s.set_value(i + 1, b" ");
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}
