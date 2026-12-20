use crate::phpcs_file::PhpcsFile;
use crate::phpcs_parameters::parameters;
use crate::phpcs_report::{Report, ReportOnly, joined};

/// Reports a required parameter behind one with a default value.
pub struct ValidDefaultValueSniff;

impl ReportOnly for ValidDefaultValueSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\ValidDefaultValueSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| matches!(f.scopes().codes[i], "function" | "fn")) {
            let open = f.next(i + 1, |j| f.is_any(j, &[b"(", b"{", b";", b"=>"]));
            let Some(open) = open.filter(|&open| f.is(open, b"(")) else {
                continue;
            };
            if f.is_member_access(f.prev_effective(i)) {
                continue;
            }
            let mut has_default = false;
            for param in parameters(f, open) {
                if param.is_variadic {
                    continue;
                }
                if let Some(default) = param.default {
                    let value = joined(f, default..param.end).trim().to_lowercase();
                    has_default = !param.has_type || value != "null" && value != "\\null";
                } else if has_default {
                    let message =
                        "Arguments with default values must be at the end of the argument list";
                    report.add(param.name, "NotAtEnd", message);
                    break;
                }
            }
        }
    }
}
