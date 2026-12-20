use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::skip_space;
use crate::text::is_space;

/// Removes "Created by PhpStorm" comments.
pub struct RemovePHPStormAnnotation;

impl Fixer for RemovePHPStormAnnotation {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Annotation\RemovePHPStormAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Annotation/RemovePHPStormAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let comments: Vec<usize> = (0..s.len())
            .filter(|&i| s.at(i).is_comment() && is_created_by_php_storm(&s.at(i).value))
            .collect();
        for &i in comments.iter().rev() {
            s.remove_at(i);
        }
        !comments.is_empty()
    }
}

fn is_created_by_php_storm(v: &[u8]) -> bool {
    let text = || {
        let star = skip_space(v, 3).filter(|_| v.starts_with(b"/**"))?;
        skip_space(v, star + 1).filter(|_| v.get(star) == Some(&b'*'))
    };
    const START: &[u8] = b"created by phpstorm";
    text().is_some_and(|text| {
        debug_assert!(!is_space(v[text]));
        v[text..]
            .get(..START.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(START))
    })
}
