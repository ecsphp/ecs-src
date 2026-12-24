use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::flag;
use crate::token::Kind;

/// Reports two strings joined by a "." that can be one: "'a' . 'b'".
#[derive(Clone, Copy, Default)]
pub struct UnnecessaryStringConcatSniff {
    pub allow_multiline: bool,
}

impl ReportOnly for UnnecessaryStringConcatSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Strings\UnnecessaryStringConcatSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let string = |i: Option<usize>| {
            i.filter(|&i| f.kind(i) == Kind::String && !f.toks[i].heredoc)
                .map(|i| (f.content(i), f.line(i)))
                .filter(|(v, _)| v.len() > 1)
        };
        for i in (0..f.len()).filter(|&i| f.is(i, b".")) {
            let before = string(f.prev_non_space(i));
            let after = string(f.next_non_space(i + 1));
            let (Some((before, line)), Some((after, after_line))) = (before, after) else {
                continue;
            };
            if self.allow_multiline && line != after_line {
                continue;
            }
            // "?" . ">" is split to not end the code
            let is_tag = matches!(
                (before[before.len() - 2], after[1]),
                (b'?', b'>') | (b'<', b'?')
            );
            if before[0] == after[0] && !is_tag {
                let message = "String concat is not required here; use a single string instead";
                report.add(i, "Found", message);
            }
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            allow_multiline: flag(options, "allowMultiline", self.allow_multiline),
        }))
    }
}
