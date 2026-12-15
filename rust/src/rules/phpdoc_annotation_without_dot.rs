use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::{char_at, is_hspace, skip_chars};
use crate::token::Kind;
use crate::type_expression::{members, parse_types};

/// Drops the dot after an annotation of one sentence and starts it in lower case.
pub struct PhpdocAnnotationWithoutDot;

impl Fixer for PhpdocAnnotationWithoutDot {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocAnnotationWithoutDotFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocAnnotationWithoutDotFixer.php")
    }

    fn priority(&self) -> i32 {
        17
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut lines = split_lines(&s.at(i).value);
            let mut is_fixed = false;
            for annotation in annotations(&lines) {
                let tag = tag_name(&lines[annotation.start..=annotation.end]);
                let next = lines.get(annotation.end + 1);
                let is_malformed =
                    next.is_some_and(|line| !line.trim_ascii_start().starts_with(b"*"));
                if !TAGS.contains(&tag.as_slice()) || is_malformed {
                    continue;
                }
                let content = lines[annotation.start..=annotation.end].concat();
                if !has_only_final_dot(&content) {
                    continue;
                }
                remove_final_dot(&mut lines[annotation.end]);
                lower_first_letter(&mut lines[annotation.start], &tag);
                is_fixed = true;
            }
            if is_fixed {
                s.set_value(i, lines.concat());
                changed = true;
            }
        }
        changed
    }
}

const TAGS: &[&[u8]] = &[
    b"throws",
    b"return",
    b"param",
    b"internal",
    b"deprecated",
    b"var",
    b"type",
];

/// Start and end of each "." or, in valid UTF-8, full-width dot.
fn dots(v: &[u8]) -> Vec<(usize, usize)> {
    let is_utf8 = std::str::from_utf8(v).is_ok();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = char_at(v, i) {
        let len = if c == char::REPLACEMENT_CHARACTER {
            1
        } else {
            c.len_utf8()
        };
        if c == '.' || (is_utf8 && c == '\u{3002}') {
            out.push((i, i + len));
        }
        i += len;
    }
    out
}

fn has_only_final_dot(v: &[u8]) -> bool {
    let dots = dots(v);
    let is_final =
        |&(_, end): &(usize, usize)| matches!(&v[skip_chars(v, end, is_hspace)..], b"" | b"\n");
    !dots.is_empty() && dots.iter().all(is_final)
}

fn remove_final_dot(line: &mut Vec<u8>) {
    let dots = dots(line);
    let found = dots.iter().enumerate().find(|&(k, &(start, end))| {
        let follows_dot = k > 0 && dots[k - 1].1 == start;
        let rest = skip_chars(line, end, is_hspace);
        !follows_dot
            && rest < line.len()
            && (rest..line.len()).all(|i| !char_at(line, i).is_some_and(is_hspace))
    });
    if let Some((_, &(start, end))) = found {
        let rest = skip_chars(line, end, is_hspace);
        line.drain(start..rest);
    }
}

/// Lowercases the first letter after the tag, its type and its variable.
fn lower_first_letter(line: &mut Vec<u8>, tag: &[u8]) {
    let is_space = |c: u8| c.is_ascii_whitespace() || c == 0x0b;
    let skip = |from: usize, accepts: &dyn Fn(u8) -> bool| {
        from + line[from..].iter().take_while(|&&c| accepts(c)).count()
    };
    let is_word = |c: u8| c == b'_' || c.is_ascii_alphanumeric();
    let star = skip(0, &is_space);
    let at = skip((star + 1).min(line.len()), &is_space);
    if line.get(star) != Some(&b'*') || line.get(at) != Some(&b'@') {
        return;
    }
    let mut end = skip(at + 1, &is_word);
    let mut text = skip(end, &is_space);
    if end == at + 1 || text == end {
        return;
    }
    if !matches!(tag, b"internal" | b"deprecated") {
        let Some(types) = parse_types(line, text) else {
            return;
        };
        let ty = members(&line[text..types.end]).0.join(&b'|');
        if !line[text..].starts_with(&ty) {
            return;
        }
        end = text + ty.len();
        text = skip(end, &is_space);
        if text == end {
            return;
        }
        if line.get(text) == Some(&b'$') {
            let name_end = skip(text + 1, &is_word);
            let after = skip(name_end, &is_space);
            if name_end > text + 1 && after > name_end {
                text = after;
            }
        }
    }
    let Some(first) = char_at(line, text).filter(|c| c.is_uppercase()) else {
        return;
    };
    let next = char_at(line, text + first.len_utf8());
    let starts_word = next.is_some_and(|c| c.is_lowercase() || (c != '\t' && is_hspace(c)));
    let mut lower = first.to_lowercase();
    if starts_word && let (Some(letter), None) = (lower.next(), lower.next()) {
        let letter = letter.to_string().into_bytes();
        line.splice(text..text + first.len_utf8(), letter);
    }
}
