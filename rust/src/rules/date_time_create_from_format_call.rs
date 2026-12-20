use crate::calls::{Scope, arguments, imports, is_constant_string, scopes};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;
use crate::token::split_binary_prefix;

/// Starts the format of "DateTime::createFromFormat()" with "!", so that the time
/// without a format is zero.
pub struct DateTimeCreateFromFormatCall;

impl Fixer for DateTimeCreateFromFormatCall {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\DateTimeCreateFromFormatCallFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/DateTimeCreateFromFormatCallFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut formats = Vec::new();
        for scope in scopes(s) {
            let calls = scope.start + 1..=scope.end;
            formats.extend(calls.filter_map(|i| format_argument(s, &scope, i)));
        }
        let mut changed = false;
        for i in formats {
            let v = &s.at(i).value;
            let (prefix, quoted) = split_binary_prefix(v);
            if quoted.len() > 2 && quoted[1] != b'!' {
                let v = [prefix, &quoted[..1], b"!", &quoted[1..]].concat();
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// The format when "::createFromFormat(" of a global date class starts at i.
fn format_argument(s: &Stream, scope: &Scope, i: usize) -> Option<usize> {
    if !s.is_punct(Some(i), b"::") {
        return None;
    }
    let name = s.next_meaningful(i)?;
    let open = s
        .next_meaningful(name)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let class = s.prev_meaningful(i)?;
    if !s.at(name).value.eq_ignore_ascii_case(b"createFromFormat")
        || !is_date_class(&s.at(class).value)
    {
        return None;
    }
    let before = s.prev_meaningful(class);
    if s.is_punct(before, b"\\") {
        let before = before.and_then(|slash| s.prev_meaningful(slash));
        if before.is_some_and(|p| s.kind(p) == Kind::Ident) {
            return None;
        }
    } else if !scope.is_global
        || imports(s).iter().any(|import| {
            !import.is_function
                && import.is_in(scope)
                && is_date_class(&import.short)
                && import.is_renamed()
        })
    {
        return None;
    }
    let arguments = arguments(s, open, s.match_forward(open)?);
    let format = s.next_meaningful(open)?;
    let is_literal = arguments.len() == 2
        && is_constant_string(s.at(format))
        && s.is_punct(s.next_meaningful(format), b",");
    is_literal.then_some(format)
}

fn is_date_class(name: &[u8]) -> bool {
    name.eq_ignore_ascii_case(b"DateTime") || name.eq_ignore_ascii_case(b"DateTimeImmutable")
}
