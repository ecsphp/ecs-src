use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{after_close_tag, end_line, has_open_tag, last_token, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Ends a file of only PHP code with exactly one line break.
pub struct Psr2EndFileNewlineSniff;

impl Fixer for Psr2EndFileNewlineSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Files/EndFileNewlineSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !has_open_tag(s, true) || has_html_after_code(s) {
            return false;
        }
        let Some(last) = last_token(s) else {
            return false;
        };
        let end = line_end(s);
        if !s.at(last).value.ends_with(b"\n") {
            end_line(s, last, end);
            return true;
        }
        let is_code = |c: &u8| !matches!(c, b' ' | b'\t' | b'\r' | b'\n');
        let Some(code) = s.tokens()[..=last]
            .iter()
            .rposition(|t| t.value.iter().any(is_code))
        else {
            return false;
        };
        let v = &s.at(code).value;
        let len = v.iter().rposition(is_code).map_or(0, |at| at + 1);
        let breaks = s.tokens()[code + 1..=last]
            .iter()
            .flat_map(|t| &t.value)
            .chain(&v[len..])
            .filter(|&&c| c == b'\n')
            .count();
        if breaks <= 1 {
            return false;
        }
        s.set_value(code, v[..len].to_vec());
        if code < last {
            s.replace_range(code + 1, last, Vec::new());
        }
        end_line(s, code, end);
        true
    }
}

fn has_html_after_code(s: &Stream) -> bool {
    let tokens = s.tokens();
    let open = tokens.iter().position(|t| t.kind == Kind::OpenTag);
    (open.map_or(0, |o| o + 1)..tokens.len()).any(|i| {
        tokens[i].kind == Kind::InlineHtml
            && !if tokens[i - 1].kind == Kind::CloseTag {
                after_close_tag(&tokens[i].value)
            } else {
                &tokens[i].value
            }
            .is_empty()
    })
}
