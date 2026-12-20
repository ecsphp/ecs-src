use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Report, ReportOnly, declaration_name, declares_class_like, file_name, text,
};

/// Reports a class with another name than its file.
pub struct ClassFileNameSniff;

impl ReportOnly for ClassFileNameSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassFileNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let file = file_name(report.path);
        let (file, extension) = file.rsplit_once('.').unwrap_or(("", &file));
        for i in (0..f.len()).filter(|&i| declares_class_like(f, i)) {
            let Some(name) = declaration_name(f, i).filter(|name| name != file) else {
                continue;
            };
            let kind = text(f, i);
            let message = format!(
                "Filename doesn't match {kind} name; expected file name \"{name}.{extension}\""
            );
            report.add(i, "NoMatch", message);
        }
    }
}
