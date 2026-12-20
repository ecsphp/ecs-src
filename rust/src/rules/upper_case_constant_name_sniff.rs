use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports a constant that is not in upper case.
pub struct UpperCaseConstantNameSniff;

impl ReportOnly for UpperCaseConstantNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\UpperCaseConstantNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            if f.is_keyword(i, b"const") {
                let end = f.next(i + 1, |j| f.is_any(j, &[b"=", b";"]));
                let name = end
                    .filter(|&end| f.is(end, b"="))
                    .and_then(|end| f.prev_effective(end));
                let Some(constant) = name.filter(|&name| name > i) else {
                    continue;
                };
                let name = String::from_utf8_lossy(f.content(constant));
                let upper = name.to_ascii_uppercase();
                if name != upper {
                    let message = format!(
                        "Class constants must be uppercase; expected {upper} but found {name}"
                    );
                    report.add(constant, "ClassConstantNotUpperCase", message);
                }
            } else if let Some(constant) = defined_constant(f, i) {
                let text = String::from_utf8_lossy(f.content(constant));
                let (namespace, name) = text.split_at(text.rfind('\\').map_or(0, |at| at + 1));
                let upper = name.to_ascii_uppercase();
                if name != upper {
                    let message = format!(
                        "Constants must be uppercase; expected {namespace}{upper} but found {namespace}{name}"
                    );
                    report.add(constant, "ConstantNotUpperCase", message);
                }
            }
        }
    }
}

/// The name in the "define()" at i.
fn defined_constant(f: &PhpcsFile, i: usize) -> Option<usize> {
    let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
    if f.kind(i) != Kind::Ident || !name.eq_ignore_ascii_case(b"define") {
        return None;
    }
    let prev = f.prev_effective(i);
    if f.is_member_access(prev) || f.is_keyword(prev, b"new") || f.attribute_closer(i).is_some() {
        return None;
    }
    let open = f.next_effective(i + 1).filter(|&open| f.is(open, b"("))?;
    f.next_effective(open + 1)
        .filter(|&name| f.is_constant_string(name))
}
