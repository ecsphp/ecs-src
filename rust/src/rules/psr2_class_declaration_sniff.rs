use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_classes::{Class, place_brace, place_closer, report_brace, space_declaration};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::fix_file;
use crate::phpcs_report::{CodingError, Report, text};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

/// Like PearClassDeclarationSniff, and checks the space in the declaration, the
/// interfaces over several lines and the place of the closing brace.
#[derive(Clone, Copy)]
pub struct Psr2ClassDeclarationSniff {
    pub indent: usize,
}

impl Default for Psr2ClassDeclarationSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl Fixer for Psr2ClassDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Classes/ClassDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for mut class in (0..f.len()).filter_map(|i| Class::named_at(f, i)) {
                class.indent = self.indent;
                place_brace(f, &class);
                space_declaration(f, &class);
                place_closer(f, class.open);
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for class in (0..f.len()).filter_map(|i| Class::named_at(f, i)) {
            report_brace(f, &class, &mut report);
            report_modifier(f, &class, &mut report);
            report_closer(f, &class, &mut report);
        }
        report.into_errors()
    }
}

pub(super) fn report_modifier(f: &PhpcsFile, class: &Class, report: &mut Report) {
    let keyword = class.keyword;
    let kind = text(f, keyword).to_lowercase();
    if let Some(modifier) = f.prev_effective(keyword)
        && f.is_any_keyword(modifier, &[b"abstract", b"final", b"readonly"])
        && f.prev_non_space(keyword) != Some(modifier)
    {
        let (code, found) = if f.line(modifier) != f.line(keyword) {
            ("NewlineBeforeKeyword", "newline".to_string())
        } else if f.is_space(keyword - 1) {
            ("SpaceBeforeKeyword", f.length(keyword - 1).to_string())
        } else {
            ("SpaceBeforeKeyword", "0".to_string())
        };
        if found != "1" {
            let modifier = text(f, modifier).to_lowercase();
            let message =
                format!("Expected 1 space between {modifier} and {kind} keywords; {found} found");
            report.add(keyword, code, message);
        }
    }
}

fn report_closer(f: &PhpcsFile, class: &Class, report: &mut Report) {
    let kind = text(f, class.keyword).to_lowercase();
    let Some(close) = f.closer(class.open) else {
        return;
    };
    let next = f.next(close + 1, |i| {
        !f.is_space(i) && f.kind(i) != Kind::Comment && !f.is_annotation(i) && !f.is(i, b";")
    });
    if next.is_some_and(|next| f.line(next) == f.line(close)) {
        let message = format!("Closing {kind} brace must be on a line by itself");
        report.add(close, "CloseBraceSameLine", message);
    }
}
