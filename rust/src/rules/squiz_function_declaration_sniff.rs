use crate::phpcs_file::PhpcsFile;
use crate::phpcs_patterns::Step::{Name, Parens, Space, Token};
use crate::phpcs_patterns::{Pattern, report_mismatches};
use crate::phpcs_report::{Report, ReportOnly};

/// Reports functions in another format than "function abc(...)".
pub struct SquizFunctionDeclarationSniff;

impl ReportOnly for SquizFunctionDeclarationSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_mismatches(f, report, PATTERNS, false);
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
