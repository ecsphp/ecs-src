use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_patterns::Step::{Name, Parens, Space, Token};
use crate::phpcs_patterns::{Pattern, report_mismatches};
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::flag;

/// Reports functions in another format than "function abc(...)".
#[derive(Default)]
pub struct SquizFunctionDeclarationSniff {
    pub ignore_comments: bool,
}

impl ReportOnly for SquizFunctionDeclarationSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            ignore_comments: flag(options, "ignoreComments", self.ignore_comments),
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_mismatches(f, report, PATTERNS, self.ignore_comments);
    }
}

const PATTERNS: &[Pattern] = &[
    Pattern {
        text: "function abc(...);",
        start: 0,
        steps: &[
            Token("function"),
            Space,
            Name,
            Token("("),
            Parens,
            Token(";"),
        ],
    },
    Pattern {
        text: "function abc(...)",
        start: 0,
        steps: &[Token("function"), Space, Name, Token("("), Parens],
    },
    Pattern {
        text: "abstract function abc(...);",
        start: 2,
        steps: &[
            Token("abstract"),
            Space,
            Token("function"),
            Space,
            Name,
            Token("("),
            Parens,
            Token(";"),
        ],
    },
];
