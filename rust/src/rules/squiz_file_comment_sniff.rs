use std::time::{SystemTime, UNIX_EPOCH};

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::Kind;

/// Rewrites the @author and @copyright tags of the file doc comment to Squiz's
/// own; a copyright keeps its leading year range, or gets the current year.
pub struct SquizFileCommentSniff;

const AUTHOR: &[u8] = b"Squiz Pty Ltd <products@squiz.net>";
const COPYRIGHT: &[u8] = b"Squiz Pty Ltd (ABN 77 084 670 600)";

const IGNORE: &[&[u8]] = &[
    b"class",
    b"interface",
    b"trait",
    b"enum",
    b"function",
    b"public",
    b"private",
    b"protected",
    b"final",
    b"static",
    b"abstract",
    b"readonly",
    b"const",
    b"include",
    b"include_once",
    b"require",
    b"require_once",
];

impl Fixer for SquizFileCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FileCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/FileCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        self.fix_in_year(s, current_year())
    }
}

impl SquizFileCommentSniff {
    /// The fix, with year as the current one.
    pub fn fix_in_year(&self, s: &mut Stream, year: i64) -> bool {
        let is_open_tag =
            |i: &usize| s.kind(*i) == Kind::OpenTag && !s.at(*i).value.starts_with(b"<?=");
        let Some(open) = (0..s.len()).find(is_open_tag) else {
            return false;
        };
        let c = (open + 1..s.len())
            .find(|&i| s.kind(i) != Kind::Whitespace)
            .unwrap_or(s.len());
        if c >= s.len() || s.kind(c) != Kind::DocComment || !s.at(c).value.ends_with(b"*/") {
            return false;
        }
        let mut next = c + 1;
        while next < s.len() {
            if s.kind(next) == Kind::Whitespace {
                next += 1;
                continue;
            }
            if let Some(end) = s.attribute_end(next) {
                next = end + 1;
                continue;
            }
            break;
        }
        if next < s.len() && s.is_any_keyword(Some(next), IGNORE) {
            return false;
        }
        let doc = s.at(c).value.to_vec();
        let mut repl: Vec<(usize, usize, Vec<u8>)> = Vec::new();
        for tag in doc_tags(&doc, line_end(s)) {
            let Some(pos) = tag.str_pos else {
                continue;
            };
            let old = &doc[pos..pos + tag.len];
            let new = match tag.name {
                b"@author" if old != AUTHOR => AUTHOR.to_vec(),
                b"@copyright" if !is_squiz_copyright(old) => {
                    let mut new = copyright_year(old)
                        .map_or_else(|| year.to_string().into_bytes(), <[u8]>::to_vec);
                    new.push(b' ');
                    new.extend_from_slice(COPYRIGHT);
                    new
                }
                _ => continue,
            };
            // the last tag at a position wins, as in a map
            repl.retain(|r| r.0 != pos);
            repl.push((pos, tag.len, new));
        }
        if repl.is_empty() {
            return false;
        }
        repl.sort_by_key(|r| std::cmp::Reverse(r.0));
        let mut doc = doc;
        for (pos, len, new) in repl {
            doc.splice(pos..pos + len, new);
        }
        s.set_value(c, doc);
        true
    }
}

/// A doc comment tag as PHP_CodeSniffer's comment tokenizer splits it, with
/// the string that follows it on the same line.
struct DocTag<'a> {
    name: &'a [u8],
    str_pos: Option<usize>,
    len: usize,
}

/// Tags of doc like PHP_CodeSniffer's Comment tokenizer: the open tag is the
/// leading "/*" run, the close tag the trailing one, and each line is padding,
/// an optional "*" (not on the first line), padding, an optional tag with its
/// padding, then the rest of the line as the string.
fn doc_tags<'a>(doc: &'a [u8], eol: &[u8]) -> Vec<DocTag<'a>> {
    let is_mark = |c: &u8| *c == b'/' || *c == b'*';
    let open = doc.iter().take_while(|c| is_mark(c)).count();
    if open == doc.len() {
        return Vec::new();
    }
    let trailing = doc[open..].iter().rev().take_while(|c| is_mark(c)).count();
    let body = &doc[open..doc.len() - trailing];
    let lines = split(body, eol);
    let mut tags = Vec::new();
    let mut pos = open;
    for (n, line) in lines.iter().enumerate() {
        let len = line.len() + if n < lines.len() - 1 { eol.len() } else { 0 };
        let str = &doc[pos..pos + len];
        let base = pos;
        pos += len;
        let mut c = skip_padding(str, 0);
        if c > 0 && c == str.len() {
            break;
        }
        if str.is_empty() {
            continue;
        }
        if n > 0 && str[c] == b'*' {
            c += 1;
        }
        c = skip_padding(str, c);
        if c >= str.len() {
            continue;
        }
        let mut name: &[u8] = b"";
        if str[c] == b'@'
            && let Some(found) = tag_name(&str[c..])
            && !found.to_ascii_lowercase().starts_with(b"@phpcs:")
        {
            name = found;
            c = skip_padding(str, c + found.len());
        }
        let end = find(&str[c..], eol).map_or(str.len(), |k| c + k);
        if name.is_empty() {
            continue;
        }
        tags.push(DocTag {
            name,
            str_pos: (end > c).then_some(base + c),
            len: end.saturating_sub(c),
        });
    }
    tags
}

fn split<'a>(v: &'a [u8], sep: &[u8]) -> Vec<&'a [u8]> {
    let mut parts = Vec::new();
    let mut start = 0;
    while let Some(k) = find(&v[start..], sep) {
        parts.push(&v[start..start + k]);
        start += k + sep.len();
    }
    parts.push(&v[start..]);
    parts
}

fn find(v: &[u8], needle: &[u8]) -> Option<usize> {
    v.windows(needle.len()).position(|w| w == needle)
}

fn skip_padding(str: &[u8], mut c: usize) -> usize {
    while c < str.len() && (str[c] == b' ' || str[c] == b'\t') {
        c += 1;
    }
    c
}

/// The first "@" plus non-space run in v, as PHP_CodeSniffer's unanchored
/// "/@[^\s]+/" finds it.
fn tag_name(v: &[u8]) -> Option<&[u8]> {
    (0..v.len()).filter(|&k| v[k] == b'@').find_map(|k| {
        let end = k
            + 1
            + v[k + 1..]
                .iter()
                .take_while(|c| !b" \t\n\r\x0b\x0c".contains(c))
                .count();
        (end > k + 1).then(|| &v[k..end])
    })
}

/// "2010-2014 Squiz Pty Ltd (ABN 77 084 670 600)"
fn is_squiz_copyright(v: &[u8]) -> bool {
    copyright_year(v).is_some_and(|year| v[year.len()..].strip_prefix(b" ") == Some(COPYRIGHT))
}

/// The leading "2010" or "2010-2014".
fn copyright_year(v: &[u8]) -> Option<&[u8]> {
    let digits =
        |from: usize| v.len() >= from + 4 && v[from..from + 4].iter().all(u8::is_ascii_digit);
    if !digits(0) {
        return None;
    }
    let len = if v.get(4) == Some(&b'-') && digits(5) {
        9
    } else {
        4
    };
    Some(&v[..len])
}

/// The current year in UTC.
fn current_year() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = i64::try_from(secs / 86400).unwrap_or(0);
    // civil_from_days, Howard Hinnant's algorithm
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}
