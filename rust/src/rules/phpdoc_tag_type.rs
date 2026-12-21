use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::{is_hspace, is_pcre_space, is_vspace};
use crate::token::Kind;

/// Writes the configured tags as annotations ("{@deprecated}" -> "@deprecated")
/// or inline ("@see" -> "{@see}"). A tag surrounded by text stays as it is.
#[derive(Clone)]
pub struct PhpdocTagType {
    /// Lowercased tag names, in config order, and whether each is inline.
    tags: Vec<(String, bool)>,
}

#[rustfmt::skip]
const DEFAULT_TAGS: &[&str] = &[
    "api", "author", "copyright", "deprecated", "example", "global", "inheritdoc",
    "internal", "license", "method", "package", "param", "property", "return",
    "see", "since", "throws", "todo", "uses", "var", "version",
];

impl Default for PhpdocTagType {
    fn default() -> Self {
        Self {
            tags: DEFAULT_TAGS
                .iter()
                .map(|t| (t.to_string(), false))
                .collect(),
        }
    }
}

impl Fixer for PhpdocTagType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// A `tags` value PHP rejects keeps the default; an empty list turns it off.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        match options.get("tags") {
            Some(Value::Array(items)) if items.is_empty() => configured.tags.clear(),
            Some(Value::Object(entries)) => {
                let mut tags: Vec<(String, bool)> = Vec::new();
                for (tag, kind) in entries {
                    let inline = match kind.as_str() {
                        Some("annotation") => false,
                        Some("inline") => true,
                        _ => return Some(Box::new(configured)),
                    };
                    let tag = tag.to_lowercase();
                    match tags.iter_mut().find(|(t, _)| *t == tag) {
                        Some(entry) => entry.1 = inline,
                        None => tags.push((tag, inline)),
                    }
                }
                configured.tags = tags;
            }
            _ => {}
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.tags.is_empty() {
            return false;
        }
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = &s.at(i).value;
            let mut parts = split(v, &self.tags);
            for k in (1..parts.len().saturating_sub(1)).step_by(2) {
                let Some((tag, name)) = tag_and_name(&parts[k]) else {
                    continue;
                };
                let name = String::from_utf8_lossy(name).to_lowercase();
                let Some(&(_, inline)) = self.tags.iter().find(|(t, _)| *t == name) else {
                    continue;
                };
                let tag = tag.to_vec();
                if inline {
                    parts[k] = [b"{".as_slice(), &tag, b"}"].concat();
                } else if !is_surrounded_by_text(&parts, k) {
                    parts[k] = tag;
                }
            }
            let content = parts.concat();
            if content != *v {
                s.set_value(i, content);
                changed = true;
            }
        }
        changed
    }
}

/// The character at i and its length, a byte that is not UTF-8 counting as one.
fn char_at(v: &[u8], i: usize) -> Option<(char, usize)> {
    let len = match *v.get(i)? {
        0..=0x7f => return Some((v[i] as char, 1)),
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0.. => 4,
        _ => 1,
    };
    let c = v.get(i..i + len).and_then(|c| std::str::from_utf8(c).ok());
    Some(match c.and_then(|c| c.chars().next()) {
        Some(c) => (c, len),
        None => (char::REPLACEMENT_CHARACTER, 1),
    })
}

/// Text and tags alternating, starting and ending with text: a tag runs from
/// "@name" or "{@name" to the end of its line, or to the space before "*/".
fn split(v: &[u8], tags: &[(String, bool)]) -> Vec<Vec<u8>> {
    let mut parts = Vec::new();
    let mut last = 0;
    let mut i = 0;
    while i < v.len() {
        let at = if v[i] == b'{' && v.get(i + 1) == Some(&b'@') {
            i + 1
        } else if v[i] == b'@' {
            i
        } else {
            i += 1;
            continue;
        };
        let name_end = tags.iter().find_map(|(name, _)| {
            let end = at + 1 + name.len();
            let word = v.get(at + 1..end)?;
            String::from_utf8_lossy(word)
                .to_lowercase()
                .eq(name)
                .then_some(end)
        });
        let Some(name_end) = name_end else {
            i += 1;
            continue;
        };
        let mut end = None;
        let mut k = name_end;
        while let Some((c, n)) = char_at(v, k) {
            if c == '\n' || (is_pcre_space(c) && v[k + n..].starts_with(b"*/")) {
                end = Some(k);
                break;
            }
            k += n;
        }
        // no line end or closer follows: no later tag can match either
        let Some(end) = end else {
            break;
        };
        parts.push(v[last..i].to_vec());
        parts.push(v[i..end].to_vec());
        last = end;
        i = end;
    }
    parts.push(v[last..].to_vec());
    parts
}

/// The tag of a part that is "@name rest" or "{@name rest}", and its name: the
/// shortest that leaves nothing or a space and more after it.
fn tag_and_name(part: &[u8]) -> Option<(&[u8], &[u8])> {
    if part.contains(&b'\n') {
        return None;
    }
    if let Some(found) = annotation(part) {
        return Some(found);
    }
    let inner = part.strip_prefix(b"{")?.strip_suffix(b"}")?;
    // blink also takes "{@see A} and {@see B}" for one tag, and breaks it
    let mut depth = 0;
    let is_one_tag = inner.iter().all(|&c| {
        depth += i32::from(c == b'{') - i32::from(c == b'}');
        depth >= 0
    });
    if !is_one_tag {
        return None;
    }
    annotation(inner)
}

fn annotation(v: &[u8]) -> Option<(&[u8], &[u8])> {
    let rest = v.strip_prefix(b"@")?;
    let mut k = 0;
    while let Some((_, n)) = char_at(rest, k) {
        k += n;
        let after = &rest[k..];
        let ends = match char_at(after, 0) {
            None => true,
            Some((c, n)) => is_pcre_space(c) && n < after.len(),
        };
        if ends {
            return Some((v, &rest[..k]));
        }
    }
    None
}

/// Text before the tag on any line of the part before it, or text on a line
/// after it.
fn is_surrounded_by_text(parts: &[Vec<u8>], k: usize) -> bool {
    has_text_before(&clean(&parts[k - 1])) || has_text_after(&clean(&parts[k + 1]))
}

/// The newline at i: "\r\n" or one vertical space, and its length.
fn newline_at(v: &[u8], i: usize) -> Option<usize> {
    if v[i..].starts_with(b"\r\n") {
        return Some(2);
    }
    char_at(v, i).filter(|&(c, _)| is_vspace(c)).map(|(_, n)| n)
}

/// Without the opener, the closer and the " * " that starts each line.
fn clean(comment: &[u8]) -> Vec<u8> {
    let mut c = comment.strip_prefix(b"/**").unwrap_or(comment).to_vec();
    if c.ends_with(b"*/") {
        c.truncate(c.len() - 2);
    } else if c.ends_with(b"*/\n") {
        c.truncate(c.len() - 3);
        c.push(b'\n');
    }
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let Some(n) = newline_at(&c, i) else {
            out.push(c[i]);
            i += 1;
            continue;
        };
        out.extend_from_slice(&c[i..i + n]);
        i += n;
        // (\h*\*)? \h*, the optional group only when a "*" follows the spaces
        let after_spaces = skip_hspace(&c, i);
        if c.get(after_spaces) == Some(&b'*') {
            i = after_spaces + 1;
        }
        i = skip_hspace(&c, i);
    }
    out
}

fn skip_hspace(v: &[u8], mut i: usize) -> usize {
    while let Some((_, n)) = char_at(v, i).filter(|&(c, _)| is_hspace(c)) {
        i += n;
    }
    i
}

/// (^|\R)\h*[^@\s] anywhere.
fn has_text_before(v: &[u8]) -> bool {
    let mut starts = vec![0];
    let mut i = 0;
    while i < v.len() {
        match newline_at(v, i) {
            Some(n) => {
                i += n;
                starts.push(i);
            }
            None => i += 1,
        }
    }
    starts.into_iter().any(|start| {
        char_at(v, skip_hspace(v, start)).is_some_and(|(c, _)| c != '@' && !is_pcre_space(c))
    })
}

/// ^.*?\R\s*[^@\s]: a newline before any "\n", then after the spaces something
/// other than "@".
fn has_text_after(v: &[u8]) -> bool {
    let mut i = 0;
    while i < v.len() {
        if let Some(n) = newline_at(v, i) {
            let mut k = i + n;
            while let Some((_, m)) = char_at(v, k).filter(|&(c, _)| is_pcre_space(c)) {
                k += m;
            }
            if char_at(v, k).is_some_and(|(c, _)| c != '@') {
                return true;
            }
        }
        if v[i] == b'\n' {
            return false;
        }
        i += char_at(v, i).map_or(1, |(_, n)| n);
    }
    false
}
