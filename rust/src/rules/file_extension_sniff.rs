use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, capitalized, declares_class_like, file_name, text};
use crate::token::Kind;

/// Reports a class in a ".php" file and a ".inc" file without a class.
pub struct FileExtensionSniff;

impl ReportOnly for FileExtensionSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Files\FileExtensionSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
        let Some(open) = f.next(0, is_open_tag) else {
            return;
        };
        let file = file_name(report.path);
        match f.next(open, |i| declares_class_like(f, i)) {
            Some(class) if file.ends_with(".php") => {
                let kind = capitalized(&text(f, class));
                let message =
                    format!("{kind} found in \".php\" file; use \".inc\" extension instead");
                report.add(open, "ClassFound", message);
            }
            None if file.ends_with(".inc") => {
                let message =
                    "No interface or class found in \".inc\" file; use \".php\" extension instead";
                report.add(open, "NoClass", message);
            }
            _ => {}
        }
    }
}
