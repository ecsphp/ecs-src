use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use std::cmp::Ordering;

use crate::doc_lines::{annotations, split_lines};
use crate::text::{char_at, is_hspace, is_pcre_space, skip_chars};
use crate::token::Kind;
use crate::type_expression::{
    callable_end, members, name, parse_types, skip_hspace, sort_types_by,
};

/// Sorts the members of phpdoc types, null first.
#[derive(Clone, Copy, Default)]
pub struct PhpdocTypesOrder {
    /// sort_algorithm "none": only null moves.
    pub keep_order: bool,
    pub null: NullAdjustment,
    pub case_sensitive: bool,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum NullAdjustment {
    #[default]
    First,
    Last,
    None,
}

impl Fixer for PhpdocTypesOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypesOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        match options.get("sort_algorithm").and_then(Value::as_str) {
            Some("alpha") => f.keep_order = false,
            Some("none") => f.keep_order = true,
            _ => {}
        }
        match options.get("null_adjustment").and_then(Value::as_str) {
            Some("always_first") => f.null = NullAdjustment::First,
            Some("always_last") => f.null = NullAdjustment::Last,
            Some("none") => f.null = NullAdjustment::None,
            _ => {}
        }
        if let Some(v) = options.get("case_sensitive").and_then(Value::as_bool) {
            f.case_sensitive = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let compare = |a: &[u8], b: &[u8]| self.compare(a, b);
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut lines = split_lines(&s.at(i).value);
            for annotation in annotations(&lines) {
                let lines = &mut lines[annotation.start..=annotation.end];
                let tag = first_tag(&lines[0]);
                if !TYPED_TAGS.contains(&tag.as_slice()) {
                    continue;
                }
                sort_annotation(lines, &tag, &compare);
                if tag == b"method" {
                    sort_signature(&mut lines[0], &compare);
                }
            }
            let v = lines.concat();
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Annotation::TAGS_WITH_TYPES
const TYPED_TAGS: &[&[u8]] = &[
    b"extends",
    b"implements",
    b"method",
    b"param",
    b"param-out",
    b"phpstan-import-type",
    b"phpstan-type",
    b"phpstan-var",
    b"property",
    b"property-read",
    b"property-write",
    b"psalm-import-type",
    b"psalm-type",
    b"psalm-var",
    b"return",
    b"throws",
    b"type",
    b"var",
];

type Compare<'a> = &'a dyn Fn(&[u8], &[u8]) -> Ordering;

impl PhpdocTypesOrder {
    /// Leading "(", "?" and "\" do not count.
    fn compare(&self, a: &[u8], b: &[u8]) -> Ordering {
        let normalize = |v: &[u8]| {
            let start = v.iter().take_while(|&&c| c == b'(').count();
            let v = v[start..].strip_prefix(b"?").unwrap_or(&v[start..]);
            v.strip_prefix(b"\\").unwrap_or(v).to_vec()
        };
        let (a, b) = (normalize(a), normalize(b));
        let (lower_a, lower_b) = (a.to_ascii_lowercase(), b.to_ascii_lowercase());
        let a_null = lower_a == b"null";
        if self.null != NullAdjustment::None && a_null != (lower_b == b"null") {
            return if a_null == (self.null == NullAdjustment::Last) {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        if self.keep_order {
            Ordering::Equal
        } else if self.case_sensitive {
            spaceship(&a, &b)
        } else {
            lower_a.cmp(&lower_b)
        }
    }
}

/// PHP 8's "<=>" on two strings: numeric strings compare as numbers.
fn spaceship(a: &[u8], b: &[u8]) -> Ordering {
    let (Some(x), Some(y)) = (numeric(a), numeric(b)) else {
        return a.cmp(b);
    };
    let (int_x, int_y) = (x.parse::<i64>(), y.parse::<i64>());
    if let (Ok(x), Ok(y)) = (&int_x, &int_y) {
        return x.cmp(y);
    }
    // an integer out of range is a float that overflowed
    let overflow = |text: &str, parsed: &Result<i64, std::num::ParseIntError>| match parsed {
        Err(e)
            if matches!(
                e.kind(),
                std::num::IntErrorKind::PosOverflow | std::num::IntErrorKind::NegOverflow
            ) =>
        {
            if text.starts_with('-') {
                -1
            } else {
                1
            }
        }
        _ => 0,
    };
    let (over_x, over_y) = (overflow(x, &int_x), overflow(y, &int_y));
    let float_x: f64 = x.parse().unwrap_or(0.0);
    let float_y: f64 = y.parse().unwrap_or(0.0);
    if over_x != 0 && over_x == over_y && float_x == float_y {
        return x.cmp(y);
    }
    if int_x.is_ok() && over_y != 0 {
        return 0.cmp(&over_y);
    }
    if int_y.is_ok() && over_x != 0 {
        return over_x.cmp(&0);
    }
    if float_x == float_y && float_x.is_infinite() {
        return x.cmp(y);
    }
    float_x.partial_cmp(&float_y).unwrap_or(Ordering::Equal)
}

/// The trimmed text of a PHP numeric string.
fn numeric(v: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(v).ok()?;
    let text = text.trim_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let digits = |v: &str| v.bytes().take_while(u8::is_ascii_digit).count();
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let whole = digits(unsigned);
    let mut rest = &unsigned[whole..];
    if let Some(fraction) = rest.strip_prefix('.') {
        let len = digits(fraction);
        if whole == 0 && len == 0 {
            return None;
        }
        rest = &fraction[len..];
    } else if whole == 0 {
        return None;
    }
    if let Some(exponent) = rest.strip_prefix(['e', 'E']) {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        let len = digits(exponent);
        if len == 0 {
            return None;
        }
        rest = &exponent[len..];
    }
    rest.is_empty().then_some(text)
}

/// The first "@name" that space or the end follows.
fn first_tag(line: &[u8]) -> Vec<u8> {
    let is_name = |c: &&u8| matches!(c, b'_' | b'-') || c.is_ascii_alphanumeric();
    let ats = line.iter().enumerate().filter(|&(_, &c)| c == b'@');
    ats.map(|(at, _)| {
        let len = line[at + 1..].iter().take_while(is_name).count();
        (at + 1, at + 1 + len)
    })
    .find(|&(start, end)| end > start && char_at(line, end).is_none_or(is_pcre_space))
    .map_or_else(Vec::new, |(start, end)| line[start..end].to_vec())
}

/// Sorts the type after the tag, which may span several lines.
fn sort_annotation(lines: &mut [Vec<u8>], tag: &[u8], compare: Compare) {
    let content = lines.concat();
    let Some(types) = types_of(&content, tag) else {
        return;
    };
    let Some(sorted) = sort_types_by(types, compare) else {
        return;
    };
    let glue = members(types).1.unwrap_or(b'|');
    let sorted = members(&sorted).0.join(&glue);
    let old = split_lines(types);
    let new = split_lines(&sorted);
    if sorted == types || old.len() != new.len() {
        return;
    }
    for ((line, old), new) in lines.iter_mut().zip(old).zip(new) {
        if let Some(at) = line.windows(old.len()).position(|part| part == old) {
            line.splice(at..at + old.len(), new);
        }
    }
}

fn types_of<'a>(content: &'a [u8], tag: &[u8]) -> Option<&'a [u8]> {
    let mut i = skip_hspace(content, 0);
    if content.starts_with(b"/**") {
        i = 3;
    } else if content.get(i) != Some(&b'*') {
        return None;
    }
    i = skip_chars(content, i, |c| c == '*' || is_hspace(c));
    let after_tag = i + 1 + tag.len();
    if content.get(i) != Some(&b'@') || content.get(i + 1..after_tag) != Some(tag) {
        return None;
    }
    let start = skip_hspace(content, after_tag);
    let end = parse_types(content, start)
        .filter(|_| start > after_tag)?
        .end;
    let ends = |at: usize| {
        char_at(content, at).is_some_and(|c| matches!(c, '.' | '$') || is_pcre_space(c))
    };
    let fits = end == content.len()
        || content[end] == b'*'
        || ends(end)
        || (content[end] == b'&' && ends(end + 1));
    fits.then(|| &content[start..end])
}

/// Sorts the types in the signature of "@method type name(type $a)".
fn sort_signature(line: &mut Vec<u8>, compare: Compare) {
    const TAG: &[u8] = b"@method";
    let after_space = |i: usize| Some(skip_hspace(line, i)).filter(|&start| start > i);
    let signature = (0..line.len())
        .filter(|&star| line[star] == b'*')
        .map(|star| skip_hspace(line, star + 1))
        .filter(|&at| line[at..].starts_with(TAG))
        .find_map(|at| {
            let types = parse_types(line, after_space(at + TAG.len())?)?;
            let start = after_space(types.end)?;
            let end = callable_end(line, name(line, start)?)?;
            Some((start, end, sort_types_by(&line[start..end], compare)?))
        });
    if let Some((start, end, sorted)) = signature {
        line.splice(start..end, sorted);
    }
}
