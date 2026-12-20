use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports php_sapi_name(), as the constant PHP_SAPI has the same value.
pub struct SAPIUsageSniff;

impl ReportOnly for SAPIUsageSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SAPIUsageSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.kind(i) == Kind::Ident) {
            let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
            if !name.eq_ignore_ascii_case(b"php_sapi_name") {
                continue;
            }
            let prev = f.prev_non_space(i);
            let is_import = prev.is_some_and(|prev| f.is_use(f.prev_effective(prev)));
            let is_declared = f.is_any_keyword(prev, &[b"function", b"const"]) && !is_import;
            if !is_declared && !f.is_member_access(prev) {
                let message = "Use the PHP_SAPI constant instead of calling php_sapi_name()";
                report.add(i, "FunctionFound", message);
            }
        }
    }
}
