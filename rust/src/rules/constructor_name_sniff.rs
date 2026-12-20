use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, declaration_name, is_function, is_simple_name, is_unnamed_class,
    place, text,
};
use crate::token::Kind;

/// Reports constructors of PHP 4, named after the class, and calls of them.
pub struct ConstructorNameSniff;

impl ReportOnly for ConstructorNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\ConstructorNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let mut class_name = String::new();
        let mut methods = Vec::new();
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Place::Class(class) = place(f, i) else {
                continue;
            };
            if f.scopes().codes[class] != "class" {
                continue;
            }
            let name = lower_class_name(f, class);
            if name != class_name {
                methods = method_names(f, class);
                class_name = name;
            }
            let method = declaration_name(f, i).unwrap_or_default().to_lowercase();
            if method.is_empty() {
                continue;
            }
            let is_old = method == class_name;
            if is_old && !methods.iter().any(|name| name == "__construct") {
                let message =
                    "PHP4 style constructors are not allowed; use \"__construct()\" instead";
                report.add(i, "OldStyle", message);
            }
            if is_old || method == "__construct" {
                report_old_calls(f, report, i, class);
            }
        }
    }
}

fn lower_class_name(f: &PhpcsFile, class: usize) -> String {
    if is_unnamed_class(f, class) {
        return "[Anonymous Class]".to_string();
    }
    declaration_name(f, class)
        .unwrap_or_default()
        .to_lowercase()
}

fn method_names(f: &PhpcsFile, class: usize) -> Vec<String> {
    let scope = f.scopes().scopes[class];
    let mut names = Vec::new();
    let mut i = scope.opener.unwrap_or(class) + 1;
    while i < scope.closer.unwrap_or(0) {
        if is_function(f, i)
            && let Some(name) = declaration_name(f, i)
        {
            names.push(name.to_lowercase());
            i = f.scopes().scopes[i].closer.unwrap_or(i);
        }
        i += 1;
    }
    names
}

/// Calls like "parent::Base()" in the method of a class that extends Base.
fn report_old_calls(f: &PhpcsFile, report: &mut Report, method: usize, class: usize) {
    let scope = f.scopes().scopes[method];
    let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
        return;
    };
    let Some(parent) = parent_name(f, class) else {
        return;
    };
    let is_parent =
        |i: usize| is_simple_name(f, i) && f.orig(i).eq_ignore_ascii_case(parent.as_bytes());
    let mut start = open;
    while let Some(colon) = (start + 1..close).find(|&i| f.is(i, b"::"))
        && let Some(name) = f.next_effective(colon + 1)
    {
        start = name;
        let names_class = f.prev_effective(colon).is_some_and(|i| {
            let words: &[&[u8]] = &[b"parent", b"self", b"static"];
            is_parent(i)
                || words
                    .iter()
                    .any(|word| f.orig(i).eq_ignore_ascii_case(word))
        });
        if names_class && is_parent(name) {
            let message = "PHP4 style calls to parent constructors are not allowed; use \"parent::__construct()\" instead";
            report.add(name, "OldStyleCall", message);
        }
    }
}

fn parent_name(f: &PhpcsFile, class: usize) -> Option<String> {
    let open = f.scopes().scopes[class].opener?;
    let extends = (class..open).find(|&i| f.is_keyword(i, b"extends"))?;
    let name = (extends + 1..open).find(|&i| !f.is_space(i))?;
    (f.kind(name) == Kind::Ident).then(|| text(f, name))
}
