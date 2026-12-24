use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_names::is_name;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_properties;

/// Reports an assignment in the condition of an if, elseif or do-while.
#[derive(Clone, Copy, Default)]
pub struct SlevomatAssignmentInCondition {
    /// "if (foo($a = 1))" is fine.
    pub ignore_assignments_inside_function_calls: bool,
}

impl ReportOnly for SlevomatAssignmentInCondition {
    const NAME: &'static str =
        r"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let key = "ignoreAssignmentsInsideFunctionCalls";
        let ignore = self.ignore_assignments_inside_function_calls;
        Some(Box::new(SlevomatAssignmentInCondition {
            ignore_assignments_inside_function_calls: sniff_properties::bool(options, key, ignore),
        }))
    }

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
            let Some(close) = keyword.and_then(|keyword| f.scopes().paren_closer(keyword)) else {
                continue;
            };
            let Some(open) = f.partner(close) else {
                continue;
            };
            let mut assignments = (open + 1..close).filter(|&j| f.is(j, b"="));
            let message = format!("Assignment in {kind} condition is not allowed.");
            if !self.ignore_assignments_inside_function_calls {
                if let Some(assign) = assignments.next() {
                    report.add(assign, "AssignmentInCondition", message);
                }
                continue;
            }
            for assign in assignments {
                let inside = f.outer_paren(assign).unwrap_or(open);
                // any name between the condition and the assignment makes it a call
                if !(open..=inside).any(|j| is_name(f, j)) {
                    report.add(assign, "AssignmentInCondition", message.clone());
                }
            }
        }
    }
}
