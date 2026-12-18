use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::is_one_column;
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Puts one space before a cast: "$a =(int) $b" -> "$a = (int) $b".
/// The "b" of a binary string is a cast too.
pub struct SpaceBeforeCast;

impl Fixer for SpaceBeforeCast {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceBeforeCastSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/SpaceBeforeCastSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if (is_cast(s, i) || is_binary_string(s, i)) && !starts_line(s, i) {
                if s.kind(i - 1) != Kind::Whitespace {
                    s.insert_at(i, space());
                    i += 1;
                    changed = true;
                } else if !s.at(i - 1).value.contains(&b'\n')
                    && !starts_line(s, i - 1)
                    && !is_one_column(s, i - 1)
                {
                    s.set_value(i - 1, b" ");
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}

/// "(int)" as PHP lexes it, whatever is before it.
fn is_cast(s: &Stream, open: usize) -> bool {
    let skip_padding = |i: usize| {
        let is_padding = s.tokens().get(i).is_some_and(|t| {
            t.kind == Kind::Whitespace && t.value.iter().all(|c| matches!(c, b' ' | b'\t'))
        });
        i + usize::from(is_padding)
    };
    if !s.is_punct(Some(open), b"(") {
        return false;
    }
    let name = skip_padding(open + 1);
    s.tokens().get(name).is_some_and(|t| {
        t.names_cast_type()
            || matches!(t.kind, Kind::Ident | Kind::Keyword)
                && t.value.eq_ignore_ascii_case(b"void")
    }) && s
        .tokens()
        .get(skip_padding(name + 1))
        .is_some_and(|t| t.is(Kind::Punct, b")"))
}

fn is_binary_string(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    t.kind == Kind::String
        && matches!(t.part, Part::Whole | Part::Head)
        && (t.value.starts_with(b"b\"") || t.value.starts_with(b"b'"))
}

fn starts_line(s: &Stream, i: usize) -> bool {
    i == 0 || s.at(i - 1).value.ends_with(b"\n")
}
