use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, capitalized, declares_class_like, pear_name, text};

/// Reports class names without a capital at the start of each word: "Foo_Bar".
pub struct PearValidClassNameSniff;

impl ReportOnly for PearValidClassNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidClassNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| declares_class_like(f, i)) {
            let name = f.next(i, |j| f.scopes().codes[j] == "string");
            let name = name.map(|name| text(f, name)).unwrap_or_default();
            let kind = capitalized(&text(f, i).to_lowercase());
            if !name.starts_with(|c: char| c.is_ascii_uppercase()) {
                let message = format!("{kind} name must begin with a capital letter");
                report.add(i, "StartWithCapital", message);
            }
            let is_wrong =
                |word: &str| word.is_empty() || word.starts_with(|c: char| c.is_ascii_lowercase());
            if !name.split('_').skip(1).any(is_wrong) {
                continue;
            }
            let message = format!("{kind} name is not valid");
            let suggested = pear_name(name.trim_matches('_'));
            if suggested.is_empty() {
                report.add(i, "Invalid", message);
            } else {
                let message = format!("{message}; consider {suggested} instead");
                report.add(i, "Invalid", message);
            }
        }
    }
}
