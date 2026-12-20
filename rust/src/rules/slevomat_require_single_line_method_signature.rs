use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, rtrim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::stream::Stream;
use crate::token::Kind;

const MAX_LENGTH: usize = 120;

/// Joins the lines of a method signature that fits on one.
pub struct RequireSingleLineMethodSignature;

impl Fixer for RequireSingleLineMethodSignature {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireSingleLineMethodSignatureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Others put each promoted property on its own line.
    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if f.is_named_function(i) && f.is_method(i) {
                    process(f, i);
                }
            }
        })
    }
}

fn process(f: &PhpcsFixer, function: usize) {
    let start = f.first_on_line(function);
    let Some(after) = f.find(function + 1..f.len(), |i| f.is(i, b"{") || f.is(i, b";")) else {
        return;
    };
    let end = if f.is(after, b";") {
        after + 1
    } else {
        f.prev_code(after).map_or(after, |last| last + 1)
    };
    if f.line(start) == f.line(end - 1) || holds_lines(f, start, end) {
        return;
    }
    let signature = join_lines(f, &f.content_of(start..end));
    if signature.len() <= MAX_LENGTH {
        f.changeset(|| f.change_range(start..end, &signature));
    }
}

/// Joining the lines would comment out code or change a string.
fn holds_lines(f: &PhpcsFile, start: usize, end: usize) -> bool {
    let is_line_comment = |i: usize| f.kind(i) == Kind::Comment && !f.orig(i).starts_with(b"/*");
    f.find(start..end, is_line_comment).is_some() || f.has_string_over_lines(start..end)
}

fn join_lines(f: &PhpcsFile, mut v: &[u8]) -> Vec<u8> {
    let mut joined = Vec::with_capacity(v.len());
    while let Some(at) = index_of(v, f.eol) {
        joined.extend_from_slice(&v[..at]);
        joined.push(b' ');
        v = &v[at + f.eol.len()..];
        let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t'));
        v = &v[blanks.count()..];
    }
    joined.extend_from_slice(v);
    let mut out = Vec::with_capacity(joined.len());
    let mut rest = joined.as_slice();
    while let [first, after @ ..] = rest {
        rest = match (first, after) {
            (b'(', [b' ', after @ ..]) => {
                out.push(b'(');
                after
            }
            (b' ', [b')', after @ ..]) => {
                out.push(b')');
                after
            }
            _ => {
                out.push(*first);
                after
            }
        };
    }
    rtrim(&out).to_vec()
}
