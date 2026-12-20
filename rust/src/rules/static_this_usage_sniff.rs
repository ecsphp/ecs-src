use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_simple_name, is_unnamed_class, modifiers};
use crate::token::Kind;

/// Reports "$this" in static methods and closures.
pub struct StaticThisUsageSniff;

impl ReportOnly for StaticThisUsageSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\StaticThisUsageSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = f.scopes();
        let has_this = |&c: &usize| matches!(scopes.codes[c], "class" | "trait" | "enum");
        for i in (0..f.len()).filter(|&i| scopes.codes[i] == "function") {
            let Some(close) = scopes.scopes[i].closer else {
                continue;
            };
            if !modifiers(f, i).is_static {
                continue;
            }
            let conditions = scopes.conditions(i);
            if f.is_closure(i) {
                // the sniff runs once for each class around
                let classes = conditions.iter().filter(|c| has_this(c)).count();
                for _ in 0..classes.max(1) {
                    check_body(f, report, i, close, "closure");
                }
            } else if conditions.last().is_some_and(has_this)
                && f.next_effective(i + 1)
                    .is_some_and(|name| is_simple_name(f, name))
            {
                check_body(f, report, i, close, "method");
            }
        }
    }
}

fn check_body(f: &PhpcsFile, report: &mut Report, start: usize, end: usize, kind: &str) {
    let scopes = f.scopes();
    let mut i = start + 1;
    while i < end {
        let has_own_this =
            scopes.codes[i] == "function" && f.is_closure(i) || is_unnamed_class(f, i);
        if has_own_this && let Some(open) = scopes.scopes[i].opener {
            check_body(f, report, i, open, kind);
            let Some(close) = scopes.scopes[i].closer else {
                return;
            };
            i = close;
        } else if f.kind(i) == Kind::Variable && *f.orig(i) == *b"$this" {
            let message =
                format!("Usage of \"$this\" in a static {kind} will cause runtime errors");
            report.add(i, "Found", message);
        }
        i += 1;
    }
}
