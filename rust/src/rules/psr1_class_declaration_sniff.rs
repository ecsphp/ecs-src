use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, declares_class_like, text};

/// Reports a class that is not alone in its file or has no namespace.
pub struct Psr1ClassDeclarationSniff;

impl ReportOnly for Psr1ClassDeclarationSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PSR1\Sniffs\Classes\ClassDeclarationSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = f.scopes();
        let declares = |i: usize| declares_class_like(f, i);
        let namespace = f.next(0, |i| scopes.codes[i] == "namespace");
        let has_namespace =
            namespace.is_some_and(|i| f.next(0, declares).is_none_or(|first| i < first));
        for i in (0..f.len()).filter(|&i| declares(i)) {
            let scope = scopes.scopes[i];
            let Some(close) = scope.closer.filter(|_| scope.condition == Some(i)) else {
                continue;
            };
            let kind = text(f, i).to_ascii_lowercase();
            if let Some(next) = f.next(close + 1, declares) {
                let message = format!("Each {kind} must be in a file by itself");
                report.add(next, "MultipleClasses", message);
            }
            if !has_namespace {
                let message = format!(
                    "Each {kind} must be in a namespace of at least one level (a top-level vendor name)"
                );
                report.add(i, "MissingNamespace", message);
            }
        }
    }
}
