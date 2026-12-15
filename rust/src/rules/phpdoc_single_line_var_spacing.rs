use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::{Kind, Token};

/// Normalizes a single-line var comment: "/**@var int   $x*/" -> "/** @var int $x */".
pub struct PhpdocSingleLineVarSpacing;

impl Fixer for PhpdocSingleLineVarSpacing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocSingleLineVarSpacingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocSingleLineVarSpacingFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.is_comment()
                && let Some(v) = normalize(&t.value)
                && v != t.value
            {
                // "/**@var" is a plain comment until it gets its space
                s.set(i, Token::new(Kind::DocComment, v));
                changed = true;
            }
        }
        changed
    }
}

fn is_blank(c: &u8) -> bool {
    matches!(c, b' ' | b'\t')
}

fn trim_blanks(v: &[u8]) -> &[u8] {
    &v[v.iter().take_while(|c| is_blank(c)).count()..]
}

/// Splits v after its leading non-whitespace.
fn split_word(v: &[u8]) -> (&[u8], &[u8]) {
    v.split_at(v.iter().take_while(|&&c| !is_space(c)).count())
}

fn normalize(v: &[u8]) -> Option<Vec<u8>> {
    let content = v.strip_prefix(b"/**")?.strip_suffix(b"*/")?;
    let rest = trim_blanks(content).strip_prefix(b"@var")?;
    if v.contains(&b'\n') || !rest.first().is_some_and(is_blank) {
        return None;
    }
    let (ty, rest) = split_word(trim_blanks(rest));
    if ty.is_empty() {
        return None;
    }
    let mut rest = trim_blanks(rest);
    let mut name: &[u8] = b"";
    if rest.starts_with(b"$") {
        let (word, after) = split_word(rest);
        if word.len() > 1 {
            (name, rest) = (word, trim_blanks(after));
        }
    }
    let mut out = b"/** @var".to_vec();
    for part in [ty, name, rest] {
        if !part.is_empty() {
            out.push(b' ');
            out.extend_from_slice(part);
        }
    }
    let end = out
        .iter()
        .rposition(|c| !matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0b))
        .map_or(0, |p| p + 1);
    out.truncate(end);
    out.extend_from_slice(b" */");
    Some(out)
}
