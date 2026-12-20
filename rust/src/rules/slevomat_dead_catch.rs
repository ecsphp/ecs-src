use crate::imports::resolve;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::stream::Stream;
use crate::token::Kind;

/// Reports a catch behind one that catches \Throwable.
pub struct DeadCatch;

impl ReportOnly for DeadCatch {
    const NAME: &'static str = r"SlevomatCodingStandard\Sniffs\Exceptions\DeadCatchSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"catch")) {
            let mut next = next_catch(f, i);
            if next.is_none() || !catches_all(f, i) {
                continue;
            }
            while let Some(catch) = next {
                report.add(
                    catch,
                    "CatchAfterThrowableCatch",
                    "Unreachable catch block.",
                );
                next = next_catch(f, catch);
            }
        }
    }
}

/// The "(" and ")" of the catch.
fn parens(f: &PhpcsFile, catch: usize) -> Option<(usize, usize)> {
    let open = f
        .next_effective(catch + 1)
        .filter(|&open| f.is(open, b"("))?;
    Some((open, f.closer(open)?))
}

fn next_catch(f: &PhpcsFile, catch: usize) -> Option<usize> {
    let body = f.next_effective(parens(f, catch)?.1 + 1)?;
    let close = f.closer(body).filter(|_| f.is(body, b"{"))?;
    f.next_effective(close + 1)
        .filter(|&next| f.is_keyword(next, b"catch"))
}

fn catches_all(f: &PhpcsFile, catch: usize) -> bool {
    let Some((open, close)) = parens(f, catch) else {
        return false;
    };
    let names: Vec<usize> = (open..close)
        .filter(|&i| f.kind(i) == Kind::Ident)
        .collect();
    let s = Stream::from_source(&f.src);
    let mut start = 0;
    let at = s.tokens().iter().position(|t| {
        start += t.value.len();
        start > f.start(open)
    });
    let at = at.unwrap_or(0);
    names
        .iter()
        .any(|&name| resolve(&s, at, f.orig(name)) == b"\\Throwable")
}
