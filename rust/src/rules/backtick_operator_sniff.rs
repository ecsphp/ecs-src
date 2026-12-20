use crate::lexer::lex;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::{Kind, Part};

/// Reports both backticks of each shell command.
pub struct BacktickOperatorSniff;

impl ReportOnly for BacktickOperatorSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\BacktickOperatorSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let mut line = 1;
        for t in lex(&f.src) {
            let v = &t.value;
            if t.kind == Kind::String {
                let opens = matches!(t.part, Part::Whole | Part::Head) && v.starts_with(b"`");
                let closes = v.ends_with(b"`") && (t.part == Part::Tail || opens && v.len() > 1);
                let last_line = line + line_breaks(v);
                let lines = [opens.then_some(line), closes.then_some(last_line)];
                for line in lines.into_iter().flatten() {
                    report.add_on_line(line, "Found", "Use of the backtick operator is forbidden");
                }
            }
            line += line_breaks(v);
        }
    }
}

fn line_breaks(v: &[u8]) -> usize {
    v.iter().filter(|&&c| c == b'\n').count()
}
