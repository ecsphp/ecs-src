use crate::phpcs_file::PhpcsFile;
use crate::phpcs_patterns::Step::{Braces, Break, Parens, Space, Token};
use crate::phpcs_patterns::{Pattern, report_mismatches};
use crate::phpcs_report::{Report, ReportOnly};

/// Reports control structures in another format than "if (...) {" and a line break.
pub struct PearControlSignatureSniff;

impl ReportOnly for PearControlSignatureSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\ControlSignatureSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_mismatches(f, report, PATTERNS, true);
    }
}

const PATTERNS: &[Pattern] = &[
    Pattern {
        text: "do {EOL...} while (...);EOL",
        start: 0,
        steps: &[
            Token("do"),
            Space,
            Token("{"),
            Break,
            Braces,
            Space,
            Token("while"),
            Space,
            Token("("),
            Parens,
            Token(";"),
            Break,
        ],
    },
    Pattern {
        text: "while (...) {EOL",
        start: 0,
        steps: &[
            Token("while"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "for (...) {EOL",
        start: 0,
        steps: &[
            Token("for"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "if (...) {EOL",
        start: 0,
        steps: &[
            Token("if"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "foreach (...) {EOL",
        start: 0,
        steps: &[
            Token("foreach"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "} else if (...) {EOL",
        start: 2,
        steps: &[
            Token("}"),
            Space,
            Token("else"),
            Space,
            Token("if"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "} elseif (...) {EOL",
        start: 2,
        steps: &[
            Token("}"),
            Space,
            Token("elseif"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
    Pattern {
        text: "} else {EOL",
        start: 2,
        steps: &[Token("}"), Space, Token("else"), Space, Token("{"), Break],
    },
    Pattern {
        text: "do {EOL",
        start: 0,
        steps: &[Token("do"), Space, Token("{"), Break],
    },
    Pattern {
        text: "match (...) {EOL",
        start: 0,
        steps: &[
            Token("match"),
            Space,
            Token("("),
            Parens,
            Space,
            Token("{"),
            Break,
        ],
    },
];
