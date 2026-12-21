use crate::calls::{called, ident, is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Uses constants instead of functions: "pi()" -> "M_PI".
pub struct FunctionToConstant;

impl Fixer for FunctionToConstant {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/FunctionToConstantFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[
            b"pi",
            b"phpversion",
            b"php_sapi_name",
            b"get_called_class",
            b"get_class",
        ])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // a call gets shorter or is left alone
        for i in called(s, |_| true).into_iter().rev() {
            if let Some((start, end, constant)) = constant_call(s, i) {
                s.replace_range(start, end, constant);
                changed = true;
            }
        }
        changed
    }
}

/// First and last token of the call at i, and the constant for it.
fn constant_call(s: &Stream, i: usize) -> Option<(usize, usize, Vec<Token>)> {
    let name = s.at(i).value.to_ascii_lowercase();
    let class = || {
        let this_class = Token::new(Kind::Keyword, b"static");
        vec![this_class, punct(b"::"), ident(b"class")]
    };
    let mut constant = match name.as_slice() {
        b"pi" => vec![ident(b"M_PI")],
        b"phpversion" => vec![ident(b"PHP_VERSION")],
        b"php_sapi_name" => vec![ident(b"PHP_SAPI")],
        b"get_called_class" | b"get_class" => class(),
        _ => return None,
    };
    if !is_global_call(s, i) {
        return None;
    }
    let open = s.next_non_whitespace(i)?;
    let mut close = s.next_non_whitespace(open)?;
    if name == b"get_class" {
        if s.is_punct(Some(close), b")") {
            constant[0] = ident(b"self");
        } else if s.at(close).value.eq_ignore_ascii_case(b"$this") {
            close = s.next_non_whitespace(close)?;
        } else {
            return None;
        }
    }
    let start = s
        .prev_non_whitespace(i)
        .filter(|&p| s.is_punct(Some(p), b"\\"));
    s.is_punct(Some(close), b")")
        .then_some((start.unwrap_or(i), close, constant))
}
