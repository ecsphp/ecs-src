use std::collections::HashMap;
use std::path::Path;

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

const REQUIRED: [(&str, &str); 2] = [
    ("svn:keywords", "Author Id Revision"),
    ("svn:eol-style", "native"),
];

/// Reports a file whose Subversion properties, from the pre-1.7 working copy
/// files in .svn/props and .svn/prop-base next to it, lack or differ from the
/// required ones. A file without them is not under version control.
pub struct SubversionPropertiesSniff;

impl ReportOnly for SubversionPropertiesSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\VersionControl\SubversionPropertiesSniff";

    fn reports_on(&self, path: &Path) -> bool {
        let (Some(dir), Some(base)) = (path.parent(), path.file_name()) else {
            return false;
        };
        let base = base.to_string_lossy();
        dir.join(format!(".svn/props/{base}.svn-work")).exists()
            || dir.join(format!(".svn/prop-base/{base}.svn-base")).exists()
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let Some((mut keys, props)) = read_properties(report.path) else {
            return;
        };
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=");
        let Some(open) = (0..f.len()).find(|&i| is_open_tag(i)) else {
            return;
        };
        for (key, _) in REQUIRED {
            if !props.contains_key(key) {
                keys.push(key.to_string());
            }
        }
        for key in keys {
            let want = REQUIRED.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
            match (props.get(&key), want) {
                (Some(value), None) => report.add(
                    open,
                    "Unexpected",
                    format!("Unexpected Subversion property \"{key}\" = \"{value}\""),
                ),
                (None, Some(want)) => report.add(
                    open,
                    "Missing",
                    format!("Missing Subversion property \"{key}\" = \"{want}\""),
                ),
                (Some(value), Some(want)) if value != want => report.add(
                    open,
                    "NoMatch",
                    format!(
                        "Subversion property \"{key}\" = \"{value}\" does not match \"{want}\""
                    ),
                ),
                _ => {}
            }
        }
    }
}

/// The keys in the order they come and the values of the svn hash files of
/// path, None when neither exists.
fn read_properties(path: &Path) -> Option<(Vec<String>, HashMap<String, String>)> {
    let dir = path.parent()?;
    let base = path.file_name()?.to_string_lossy();
    let mut keys = Vec::new();
    let mut props = HashMap::new();
    let mut found = false;
    for file in [
        dir.join(format!(".svn/props/{base}.svn-work")),
        dir.join(format!(".svn/prop-base/{base}.svn-base")),
    ] {
        let Ok(data) = std::fs::read(file) else {
            continue;
        };
        found = true;
        let mut at = 0;
        while let Some(n) = read_length(&data, &mut at) {
            let key = read_bytes(&data, &mut at, n);
            let Some(m) = read_length(&data, &mut at) else {
                break;
            };
            if !props.contains_key(&key) {
                keys.push(key.clone());
            }
            props.insert(key, read_bytes(&data, &mut at, m));
        }
    }
    found.then_some((keys, props))
}

/// The length of a "K 13" or "V 6" line, None at "END" or the end.
fn read_length(data: &[u8], at: &mut usize) -> Option<usize> {
    let rest = &data[(*at).min(data.len())..];
    let len = rest
        .iter()
        .position(|&b| b == b'\n')
        .map_or(rest.len(), |p| p + 1);
    *at += len;
    let line = String::from_utf8_lossy(&rest[..len]);
    let line = line.trim();
    if line == "END" || line.len() < 2 {
        return None;
    }
    Some(line.get(2..).and_then(|n| n.parse().ok()).unwrap_or(0))
}

/// The n bytes at at, and the newline after them.
fn read_bytes(data: &[u8], at: &mut usize, n: usize) -> String {
    let start = (*at).min(data.len());
    let end = (start + n).min(data.len());
    *at = end + 1;
    String::from_utf8_lossy(&data[start..end]).into_owned()
}
