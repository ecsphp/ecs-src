use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::phpcs_scope::Code;

/// Reports a control structure with nothing but comments in its body.
pub struct EmptyStatementSniff;

impl ReportOnly for EmptyStatementSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\EmptyStatementSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = f.scopes();
        for i in (0..f.len()).filter(|&i| KEYWORDS.contains(&scopes.codes[i])) {
            let Some(open) = scopes.scopes[i].opener else {
                continue;
            };
            // the sniff does not look at the token before the closer
            let end = scopes.scopes[i].closer.unwrap_or(0).saturating_sub(1);
            if (open + 1..end).all(|j| f.is_empty(j)) {
                let name = text(f, i).to_ascii_uppercase();
                let code = format!("Detected{}{}", &name[..1], name[1..].to_ascii_lowercase());
                report.add(i, &code, format!("Empty {name} statement detected"));
            }
        }
    }
}

const KEYWORDS: &[Code] = &[
    "try", "catch", "finally", "do", "else", "elseif", "for", "foreach", "if", "switch", "while",
    "match",
];
