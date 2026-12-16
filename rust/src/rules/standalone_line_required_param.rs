use crate::array_items::{break_items, parameters};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::ends_word;
use crate::token::{Kind, Token};

/// Puts each parameter of a public method with #[Required] or @required on its own line.
pub struct StandaloneLineRequiredParam;

impl Fixer for StandaloneLineRequiredParam {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLineRequiredParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/StandaloneLineRequiredParamFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"function") || !is_public_and_required(s, i) {
                continue;
            }
            let name = s.next_meaningful(i);
            if let Some((open, close)) = name.and_then(|name| parameters(s, name)) {
                changed |= break_items(s, open, close);
            }
        }
        changed
    }
}

fn is_public_and_required(s: &Stream, function: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[
        b"protected",
        b"private",
        b"static",
        b"final",
        b"abstract",
        b"readonly",
    ];
    let (mut is_public, mut is_required) = (false, false);
    let mut i = function;
    while i > 0 {
        i -= 1;
        if let Some(start) = s.attribute_start_of(i) {
            is_required |= (start..=i).any(|j| {
                let is_name = s.kind(j) == Kind::Ident && s.at(j).value == b"Required";
                has_tag(s.at(j)) || (is_name && !is_argument_name(s, j))
            });
            i = start;
        } else if s.is_keyword(Some(i), b"public") {
            is_public = true;
        } else if s.at(i).is_trivia() {
            is_required |= has_tag(s.at(i));
        } else if !s.is_any_keyword(Some(i), MODIFIERS) {
            break;
        }
    }
    is_public && is_required
}

fn has_tag(t: &Token) -> bool {
    const TAG: &[u8] = b"@required";
    t.kind == Kind::DocComment
        && (0..t.value.len()).any(|i| {
            let tag = t.value.get(i..i + TAG.len());
            tag.is_some_and(|tag| tag.eq_ignore_ascii_case(TAG))
                && ends_word(&t.value, i + TAG.len())
        })
}

fn is_argument_name(s: &Stream, i: usize) -> bool {
    s.next_meaningful(i)
        .is_some_and(|colon| s.is_named_argument_colon(colon))
}
