use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports an assignment in the condition of an if, elseif or do-while.
pub struct SlevomatAssignmentInCondition;

impl ReportOnly for SlevomatAssignmentInCondition {
    const NAME: &'static str =
        r"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let codes = &f.scopes().codes;
        for i in 0..f.len() {
            let (kind, keyword) = match codes[i] {
                "if" => ("if", Some(i)),
                "elseif" => ("elseif", Some(i)),
                "do" => {
                    let close = f.scopes().scopes[i].closer;
                    let keyword =
                        close.and_then(|close| f.next(close + 1, |j| codes[j] == "while"));
                    ("do-while", keyword)
                }
                _ => continue,
            };
            if let Some(close) = keyword.and_then(|keyword| f.scopes().paren_closer(keyword))
                && let Some(open) = f.partner(close)
                && let Some(assign) = (open + 1..close).find(|&j| f.is(j, b"="))
            {
                let message = format!("Assignment in {kind} condition is not allowed.");
                report.add(assign, "AssignmentInCondition", message);
            }
        }
    }
}
