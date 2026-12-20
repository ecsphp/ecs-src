use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, capitalized, declares_class_like, joined, text};

/// Reports class names that are not in PascalCase.
pub struct SquizValidClassNameSniff;

impl ReportOnly for SquizValidClassNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ValidClassNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| declares_class_like(f, i)) {
            let scope = f.scopes().scopes[i];
            let Some(open) = scope.opener.filter(|_| scope.condition == Some(i)) else {
                continue;
            };
            let start = f
                .next_effective(i + 1)
                .map_or(open, |start| start.min(open));
            let end = (start..open).find(|&j| f.is_empty(j) || f.is(j, b":"));
            let name = joined(f, start..end.unwrap_or(start + 1));
            let is_valid = name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.chars().all(|c| c.is_ascii_alphanumeric());
            if !is_valid {
                let kind = capitalized(&text(f, i));
                let message = format!("{kind} name \"{name}\" is not in PascalCase format");
                report.add(start, "NotPascalCase", message);
            }
        }
    }
}
