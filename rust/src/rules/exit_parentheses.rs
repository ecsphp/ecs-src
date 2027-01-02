use crate::calls::punct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Adds parentheses to "exit" and "die": "exit;" -> "exit();".
#[derive(Default)]
pub struct ExitParentheses {}

impl Fixer for ExitParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\ExitParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/ExitParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if is_bare_exit(s, i) {
                s.insert_slice_at(i + 1, vec![punct(b"("), punct(b")")]);
                changed = true;
            }
        }
        changed
    }
}

/// An "exit" or "die" without parentheses that is no name and no label of a case.
fn is_bare_exit(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    let is_exit = t.kind == Kind::Ident
        && (t.value.eq_ignore_ascii_case(b"exit") || t.value.eq_ignore_ascii_case(b"die"));
    if !is_exit {
        return false;
    }
    let (prev, next) = (s.prev_meaningful(i), s.next_meaningful(i));
    let is_name = s.is_any_punct(prev, &[b"->", b"?->", b"::", b"\\"])
        || s.is_any_punct(next, &[b"=", b"\\"])
        || next.is_some_and(|colon| s.is_named_argument_colon(colon))
        || is_trait_alias(s, prev, next)
        || is_interpolated_key(s, i);
    !is_name && !s.is_punct(next, b"(") && !s.is_keyword(prev, b"case")
}

/// "use A { exit as private die; }"
fn is_trait_alias(s: &Stream, prev: Option<usize>, next: Option<usize>) -> bool {
    s.is_any_keyword(prev, &[b"as", b"public", b"protected", b"private"])
        || s.is_keyword(next, b"as")
}

/// The key in "$a[exit]" inside of a string, unlike the code in "{$a[exit]}".
fn is_interpolated_key(s: &Stream, i: usize) -> bool {
    let Some(before) = i.checked_sub(3) else {
        return false;
    };
    // only in a string can a variable follow a string, name, variable or "]"
    let t = s.at(before);
    let in_string = match t.kind {
        Kind::String => {
            // the "{" of "{$a[exit]}" is the end of the string before it
            let opens_code = t.value.ends_with(b"{") && !t.value.ends_with(b"\\{");
            matches!(t.part, Part::Head | Part::Mid) && !opens_code
        }
        Kind::Variable | Kind::Ident => true,
        _ => s.is_punct(Some(before), b"]"),
    };
    in_string && s.kind(before + 1) == Kind::Variable && s.is_punct(Some(before + 2), b"[")
}
