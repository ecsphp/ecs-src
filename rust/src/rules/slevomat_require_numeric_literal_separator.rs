use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::{flag, int};
use crate::token::Kind;

/// Reports a numeric literal without "_" separators that has
/// min_digits_before digits at its start or min_digits_after digits after its
/// decimal point. "enable" is on by default, as on every PHP version ECS runs on.
#[derive(Clone, Copy)]
pub struct RequireNumericLiteralSeparator {
    pub enable: bool,
    pub min_digits_before: i64,
    pub min_digits_after: i64,
    pub ignore_octal_numbers: bool,
}

impl Default for RequireNumericLiteralSeparator {
    fn default() -> Self {
        Self {
            enable: true,
            min_digits_before: 4,
            min_digits_after: 4,
            ignore_octal_numbers: true,
        }
    }
}

impl RequireNumericLiteralSeparator {
    fn requires_separator(&self, number: &[u8]) -> bool {
        if number.contains(&b'_') {
            return false;
        }
        let is_octal = number.len() > 1
            && number[0] == b'0'
            && number[1..].iter().all(|c| (b'0'..=b'7').contains(c));
        if self.ignore_octal_numbers && is_octal {
            return false;
        }
        // a negative count never matches, as in the regex of the sniff
        let starts_with_digits = |from: &[u8], count: i64| {
            count >= 0 && from.iter().take_while(|c| c.is_ascii_digit()).count() as i64 >= count
        };
        let after = number
            .iter()
            .position(|&c| c == b'.')
            .is_some_and(|dot| starts_with_digits(&number[dot + 1..], self.min_digits_after));
        starts_with_digits(number, self.min_digits_before) || after
    }
}

impl ReportOnly for RequireNumericLiteralSeparator {
    const NAME: &'static str =
        r"SlevomatCodingStandard\Sniffs\Numbers\RequireNumericLiteralSeparatorSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        if !self.enable {
            return;
        }
        for i in (0..f.len()).filter(|&i| f.kind(i) == Kind::Number) {
            if self.requires_separator(f.orig(i)) {
                report.add(
                    i,
                    "RequiredNumericLiteralSeparator",
                    "Use of numeric literal separator is required.",
                );
            }
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            enable: flag(options, "enable", self.enable),
            min_digits_before: int(
                options,
                "minDigitsBeforeDecimalPoint",
                self.min_digits_before,
            ),
            min_digits_after: int(options, "minDigitsAfterDecimalPoint", self.min_digits_after),
            ignore_octal_numbers: flag(options, "ignoreOctalNumbers", self.ignore_octal_numbers),
        }))
    }
}
