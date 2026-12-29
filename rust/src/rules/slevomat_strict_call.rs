use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::token::Kind;

/// The functions with the position of their strict parameter.
const FUNCTIONS: &[(&str, usize)] = &[
    ("in_array", 3),
    ("array_search", 3),
    ("base64_decode", 2),
    ("array_keys", 3),
];

/// Reports a call of in_array, array_search, base64_decode or array_keys that
/// leaves out its strict parameter or passes false to it.
pub struct StrictCall;

impl ReportOnly for StrictCall {
    const NAME: &'static str = r"SlevomatCodingStandard\Sniffs\Functions\StrictCallSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.kind(i) == Kind::Ident) {
            let Some(open) = f.next_effective(i + 1).filter(|&open| f.is(open, b"(")) else {
                continue;
            };
            let Some(close) = f.closer(open) else {
                continue;
            };
            let full = text(f, i).to_lowercase();
            let name = full.trim_start_matches('\\');
            let Some(&(_, strict)) = FUNCTIONS.iter().find(|(n, _)| *n == name) else {
                continue;
            };
            let prev = f.prev_effective(i);
            if f.is(prev, b"->") || f.is(prev, b"::") || f.is_keyword(prev, b"function") {
                continue;
            }
            let mut commas = Vec::new();
            let mut j = open + 1;
            while j < close {
                if f.is(j, b"(") || f.is_short_array(j) {
                    j = f.closer(j).unwrap_or(j);
                } else if f.is(j, b",") {
                    commas.push(j);
                }
                j += 1;
            }
            let last_comma = commas.last().copied();
            let trailing_comma = last_comma
                .is_some_and(|c| f.next_effective(c + 1).is_none_or(|next| next >= close));
            let params = commas.len() + 1 - usize::from(trailing_comma);
            if params == strict {
                let end = if trailing_comma {
                    last_comma.unwrap()
                } else {
                    close
                };
                let value: Vec<u8> = (commas[strict - 2] + 1..end)
                    .flat_map(|k| f.content(k).to_vec())
                    .collect();
                if !trim(&value).eq_ignore_ascii_case(b"false") {
                    continue;
                }
                let message = format!("Strict parameter should be set to true in {name}() call.");
                report.add(i, "NonStrictComparison", message);
            } else if params + 1 == strict {
                let message = format!("Strict parameter missing in {name}() call.");
                report.add(i, "StrictParameterMissing", message);
            }
        }
    }
}
