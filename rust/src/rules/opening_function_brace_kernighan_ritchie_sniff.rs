use crate::calls::{punct, relex, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, function_body, through_first_break};
use crate::json::Value;
use crate::phpcs::{is_annotation, line_end};
use crate::signatures::is_closure;
use crate::sniff_options::flag;
use crate::statements::breaks_between;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the "{" of a function or method at the end of the line before it.
pub struct OpeningFunctionBraceKernighanRitchieSniff {
    pub check_functions: bool,
    pub check_closures: bool,
}

impl Default for OpeningFunctionBraceKernighanRitchieSniff {
    fn default() -> Self {
        Self {
            check_functions: true,
            check_closures: false,
        }
    }
}

impl Fixer for OpeningFunctionBraceKernighanRitchieSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceKernighanRitchieSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Functions/OpeningFunctionBraceKernighanRitchieSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            check_functions: flag(options, "checkFunctions", self.check_functions),
            check_closures: flag(options, "checkClosures", self.check_closures),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_checked = |s: &Stream, i: usize| {
            if is_closure(s, i) {
                self.check_closures
            } else {
                self.check_functions
            }
        };
        let eol = line_end(s);
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if let Some((open, _)) = function_body(s, i).filter(|_| is_checked(s, i)) {
                changed |= fix_brace(s, open, eol);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_brace(s: &mut Stream, open: usize, eol: &[u8]) -> bool {
    let breaks_after = shares_line(s, open, true);
    let Some(last) = s.prev_meaningful(open) else {
        return false;
    };
    if breaks_between(s, last, open) > 0 {
        let ends_line = s.kind(open + 1) == Kind::Whitespace && s.at(open + 1).has_newline();
        if ends_line {
            let rest = through_first_break(&s.at(open + 1).value).len();
            let rest = s.at(open + 1).value[rest..].to_vec();
            s.set_value(open + 1, rest);
            if s.kind(open - 1) == Kind::Whitespace && s.at(open - 1).has_newline() {
                let v = &s.at(open - 1).value;
                let kept = v[..v.len() - after_last_break(v).len()].to_vec();
                s.set_value(open - 1, kept);
            }
        }
        let text = if breaks_after { eol } else { b"" };
        s.set(open, Token::new(Kind::Whitespace, text));
        s.insert_slice_at(last + 1, vec![space(), punct(b"{")]);
        return true;
    }
    if breaks_after {
        s.insert_at(open + 1, Token::new(Kind::Whitespace, eol));
    }
    if s.kind(open - 1) != Kind::Whitespace {
        s.insert_at(open, space());
    } else if s.phpcs_width(open - 1) != 1 || s.at(open - 1).value == b"\t" {
        s.set(open - 1, space());
    } else {
        return breaks_after;
    }
    true
}

/// Something that has to go to the next line follows the "{" at open.
pub(super) fn shares_line(s: &Stream, open: usize, allows_close_tag: bool) -> bool {
    let is_ignored = |i: &usize| {
        let t = s.at(*i);
        t.kind == Kind::Whitespace || t.is_comment() && is_annotation(&t.value)
    };
    let next = (open + 1..s.len()).find(|i| !is_ignored(i));
    next.is_some_and(|next| {
        breaks_between(s, open, next) == 0
            && !s.is_punct(Some(next), b"}")
            && !(allows_close_tag && s.kind(next) == Kind::CloseTag)
    })
}
