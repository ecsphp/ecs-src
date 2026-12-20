use super::slevomat_require_single_line_call::line_start;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, rtrim, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::stream::Stream;
use crate::token::Kind;

const MAX_LENGTH: usize = 120;

/// Joins the lines of a condition that fits on one, or is just one expression.
pub struct RequireSingleLineCondition;

impl Fixer for RequireSingleLineCondition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireSingleLineConditionSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    /// RequireMultiLineCondition splits them.
    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if f.is_any_keyword(i, &[b"if", b"elseif", b"while"]) {
                    process(f, i);
                }
            }
        })
    }
}

fn process(f: &PhpcsFixer, keyword: usize) {
    let Some(open) = f.next_code(keyword).filter(|&open| f.is(open, b"(")) else {
        return;
    };
    let Some(closer) = f.partner(open) else {
        return;
    };
    if f.line(open) == f.line(closer)
        || f.find(open..closer, |i| f.kind(i) == Kind::Comment)
            .is_some()
        || f.has_string_over_lines(open..closer)
    {
        return;
    }
    let condition = join_lines(f, &f.content_of(open + 1..closer));
    let is_operator = |i: usize| {
        f.is(i, b"&&") || f.is(i, b"||") || f.is_any_keyword(i, &[b"and", b"or", b"xor"])
    };
    let length = line_start(f, open).len()
        + condition.len()
        + rtrim(&f.content_of(closer..f.last_on_line(closer) + 1)).len();
    if length > MAX_LENGTH && f.find(open..closer, is_operator).is_some() {
        return;
    }
    f.changeset(|| {
        f.add(open, &condition);
        f.remove(open + 1..closer);
    });
}

fn join_lines(f: &PhpcsFile, mut v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    while let Some(at) = index_of(v, f.eol) {
        out.extend_from_slice(&v[..at]);
        out.push(b' ');
        v = &v[at + f.eol.len()..];
        let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t'));
        v = &v[blanks.count()..];
    }
    out.extend_from_slice(v);
    trim(&out).to_vec()
}
