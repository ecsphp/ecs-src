use crate::calls::{arguments, called, ident, is_global_call, punct, relex};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns "strpos($a, $b) === 0" into "str_starts_with($a, $b)" and
/// "strpos($a, $b) !== false" into "str_contains($a, $b)". With
/// modernize_stripos also stripos(), its arguments wrapped in strtolower().
#[derive(Clone, Copy, Default)]
pub struct ModernizeStrpos {
    pub modernize_stripos: bool,
}

impl Fixer for ModernizeStrpos {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\ModernizeStrposFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/ModernizeStrposFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"strpos", b"stripos"])
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("modernize_stripos").and_then(Value::as_bool) {
            f.modernize_stripos = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let is_wanted = |name: &[u8]| {
            name.eq_ignore_ascii_case(b"strpos")
                || (self.modernize_stripos && name.eq_ignore_ascii_case(b"stripos"))
        };
        for i in called(s, is_wanted).into_iter().rev() {
            let is_case_insensitive = !s.at(i).value.eq_ignore_ascii_case(b"strpos");
            if !is_global_call(s, i) {
                continue;
            }
            let open = s.next_meaningful(i);
            let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?)))
            else {
                continue;
            };
            if arguments(s, open, close).len() != 2 {
                continue;
            }
            let comparison = comparison(s, i, Stream::prev_meaningful)
                .or_else(|| comparison(s, close, Stream::next_meaningful));
            if let Some((operator, operand)) = comparison {
                fix_call(s, i, operator, operand, is_case_insensitive);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "===" or "!==" next to the call, and the 0 or false behind it.
fn comparison(
    s: &Stream,
    i: usize,
    next: fn(&Stream, usize) -> Option<usize>,
) -> Option<(usize, usize)> {
    const BINDS_STRONGER: &[&[u8]] = &[
        b"--", b"++", b">=", b"<=", b"**", b"<<", b">>", b"!", b"%", b"*", b"+", b"-", b".", b"/",
        b"<", b">", b"~",
    ];
    let mut operator = next(s, i)?;
    if s.is_punct(Some(operator), b"\\") {
        operator = next(s, operator)?;
    }
    if !s.is_any_punct(Some(operator), &[b"===", b"!=="]) {
        return None;
    }
    let operand = next(s, operator)?;
    let is_compared =
        s.at(operand).is(Kind::Number, b"0") || s.at(operand).value.eq_ignore_ascii_case(b"false");
    let after = next(s, operand);
    let belongs_to_other =
        s.is_any_punct(after, BINDS_STRONGER) || s.is_keyword(after, b"instanceof");
    (is_compared && !belongs_to_other).then_some((operator, operand))
}

fn fix_call(
    s: &mut Stream,
    mut name: usize,
    operator: usize,
    operand: usize,
    is_case_insensitive: bool,
) {
    let is_same = s.is_punct(Some(operator), b"===");
    let is_false = s.kind(operand) == Kind::Ident;
    let function: &[u8] = if is_false {
        b"str_contains"
    } else {
        b"str_starts_with"
    };
    s.clear_and_merge_space(operator);
    s.clear_and_merge_space(operand);
    s.clear_and_merge_space(name);
    if is_same == is_false {
        let slash = s
            .prev_meaningful(name)
            .filter(|&p| s.is_punct(Some(p), b"\\"));
        s.insert_at(slash.unwrap_or(name), punct(b"!"));
        name += 1;
    }
    s.insert_at(name, ident(function));
    if is_case_insensitive {
        wrap_arguments_in_strtolower(s, name);
    }
}

/// Wraps both arguments of the call in strtolower(), with the index arithmetic
/// of PHP-CS-Fixer.
fn wrap_arguments_in_strtolower(s: &mut Stream, function: usize) {
    let is_qualified = function > 0 && s.is_punct(Some(function - 1), b"\\");
    let slash = usize::from(is_qualified);
    let Some(open) = s.next_meaningful(function) else {
        return;
    };
    let Some(close) = s.match_forward(open) else {
        return;
    };
    let arguments = arguments(s, open, close);
    let (Some(&first), Some(&last)) = (arguments.first(), arguments.last()) else {
        return;
    };
    let mut first_start = first.0;
    let first_end = first.1 + 3 + slash;
    let starts_with_space = s.kind(last.0) == Kind::Whitespace;
    let mut second_start = if starts_with_space {
        s.next_meaningful(last.0).unwrap_or(last.0)
    } else {
        last.0
    };
    second_start += 3 + slash;
    let second_end = last.1 + 6 + slash + usize::from(starts_with_space);

    let insert = |s: &mut Stream, at: usize, tokens: &[Token]| {
        let at = at.min(s.len());
        for t in tokens.iter().rev() {
            s.insert_at(at, t.clone());
        }
    };
    let call = [ident(b"strtolower"), punct(b"(")];
    if is_qualified {
        insert(s, first_start, &[punct(b"\\")]);
        first_start += 1;
    }
    insert(s, first_start, &call);
    insert(s, first_end, &[punct(b")")]);
    if is_qualified {
        insert(s, second_start, &[punct(b"\\")]);
        second_start += 1;
    }
    insert(s, second_start, &call);
    insert(s, second_end, &[punct(b")")]);
}
