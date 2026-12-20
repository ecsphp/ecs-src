//! The tags that PEAR wants in the doc comments of files and classes.

use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_report::{Report, capitalized, pear_name, text};

struct Tag {
    name: &'static str,
    is_required: bool,
    can_repeat: bool,
}

const fn tag(name: &'static str, is_required: bool, can_repeat: bool) -> Tag {
    Tag {
        name,
        is_required,
        can_repeat,
    }
}

/// In the order they have to come.
const TAGS: &[Tag] = &[
    tag("@category", true, false),
    tag("@package", true, false),
    tag("@subpackage", false, false),
    tag("@author", true, true),
    tag("@copyright", false, true),
    tag("@license", true, false),
    tag("@version", false, false),
    tag("@link", true, true),
    tag("@see", false, true),
    tag("@since", false, false),
    tag("@deprecated", false, false),
];

/// Checks the doc comment from open to close, that of a "file" or a "class".
pub fn report_tags(f: &PhpcsFile, report: &mut Report, open: usize, close: usize, kind: &str) {
    let all: Vec<usize> = (open..close)
        .filter(|&i| f.doc(i) == Some(DocPart::Tag))
        .collect();
    let mut found: Vec<(&Tag, usize)> = Vec::new();
    for &i in &all {
        let Some(tag) = TAGS.iter().find(|tag| tag.name.as_bytes() == f.orig(i)) else {
            continue;
        };
        let name = tag.name;
        let code = capitalized(&name[1..]);
        if !tag.can_repeat && found.iter().any(|(other, _)| other.name == name) {
            let message = format!("Only one {name} tag is allowed in a {kind} comment");
            report.add(i, &format!("Duplicate{code}Tag"), message);
        }
        found.push((tag, i));
        let content = (i..close).find(|&j| f.doc(j) == Some(DocPart::Text));
        if content.is_none_or(|j| f.line(j) != f.line(i)) {
            let message = format!("Content missing for {name} tag in {kind} comment");
            report.add(i, &format!("Empty{code}Tag"), message);
        }
    }
    let mut position = 0;
    for tag in TAGS {
        let name = tag.name;
        let code = capitalized(&name[1..]);
        let same = |&&(other, _): &&(&Tag, usize)| other.name == name;
        if !found.iter().any(|item| same(&item)) {
            if tag.is_required {
                let message = format!("Missing {name} tag in {kind} comment");
                report.add(close, &format!("Missing{code}Tag"), message);
            }
            continue;
        }
        for &(_, i) in found.iter().filter(same) {
            report_content(f, report, name, i);
        }
        let Some(item) = found.get(position) else {
            break;
        };
        if !same(&item) {
            let message = format!(
                "The tag in position {} should be the {name} tag",
                position + 1
            );
            report.add(all[position], &format!("{code}TagOrder"), message);
        }
        position += 1;
        position += found[position..].iter().take_while(same).count();
    }
}

fn report_content(f: &PhpcsFile, report: &mut Report, name: &str, i: usize) {
    if i + 2 >= f.len() || f.doc(i + 2) != Some(DocPart::Text) {
        return;
    }
    let content = text(f, i + 2);
    match name {
        "@category" | "@subpackage" if !is_pear_name(&content) => {
            let kind = capitalized(&name[1..]);
            let suggested = pear_name(&content.replace(' ', "_"));
            let message =
                format!("{kind} name \"{content}\" is not valid; consider \"{suggested}\" instead");
            report.add(i, &format!("Invalid{kind}"), message);
        }
        "@package" if !is_pear_name(&content) => {
            let words = content.replace(' ', "_");
            let is_allowed = |c: &char| c.is_ascii_alphabetic() || *c == '_';
            let words: String = words.trim_matches('_').chars().filter(is_allowed).collect();
            let message = format!("Package name \"{content}\" is not valid");
            if words.is_empty() {
                report.add(i, "InvalidPackageValue", message);
            } else {
                let suggested = pear_name(&words);
                let message = format!("{message}; consider \"{suggested}\" instead");
                report.add(i, "InvalidPackage", message);
            }
        }
        "@author" if !is_author(&content) => report.add(
            i,
            "InvalidAuthors",
            "Content of the @author tag must be in the form \"Display Name <username@example.com>\"",
        ),
        "@copyright" => report_copyright(report, i, &content),
        "@license" if !is_license(&content) => report.add(
            i,
            "IncompleteLicense",
            "@license tag must contain a URL and a license name",
        ),
        _ => {}
    }
}

/// Common::isUnderscoreName.
fn is_pear_name(name: &str) -> bool {
    !name.contains(' ')
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && !name
            .split('_')
            .any(|word| word.starts_with(|c: char| c.is_ascii_lowercase()))
}

/// "Display Name <username@example.com>"
fn is_author(v: &str) -> bool {
    let Some((name, mail)) = v.split_once('<') else {
        return false;
    };
    let Some((user, domain)) = mail.strip_suffix('>').and_then(|v| v.split_once('@')) else {
        return false;
    };
    let Some((host, top)) = domain.rsplit_once('.') else {
        return false;
    };
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let in_user = |c: char| is_word(c) || "-+".contains(c);
    name.ends_with(|c: char| c.is_ascii_whitespace())
        && user.starts_with(in_user)
        && user.ends_with(in_user)
        && user.chars().all(|c| in_user(c) || c == '.')
        && host.len() > 1
        && host.starts_with(|c: char| c.is_ascii_alphanumeric())
        && host.ends_with(|c: char| c.is_ascii_alphanumeric())
        && host.chars().all(|c| is_word(c) || "-.".contains(c))
        && top.len() > 1
        && top.chars().all(|c| c.is_ascii_alphabetic())
}

/// "2012-2024 Holder" or "2012 Holder"
fn report_copyright(report: &mut Report, i: usize, v: &str) {
    let year = |v: &str| v.len() >= 4 && v.bytes().take(4).all(|c| c.is_ascii_digit());
    let names_holder = |v: &str| v.strip_prefix(' ').is_some_and(|holder| !holder.is_empty());
    let rest = if year(v) { &v[4..] } else { "" };
    let mut chars = rest.chars();
    let separator = chars.next();
    let end = chars.as_str();
    let is_range = separator.is_some_and(|c| c.is_ascii()) && year(end);
    if is_range && names_holder(&end[4..]) {
        if separator != Some('-') {
            let message = "A hyphen must be used between the earliest and latest year";
            report.add(i, "CopyrightHyphen", message);
        }
    } else if !names_holder(rest) {
        let message = "@copyright tag must contain a year and the name of the copyright holder";
        report.add(i, "IncompleteCopyright", message);
    }
}

/// A URL, a space and a name.
fn is_license(v: &str) -> bool {
    let is_space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c');
    v.find(is_space).is_some_and(|at| at > 0)
}
