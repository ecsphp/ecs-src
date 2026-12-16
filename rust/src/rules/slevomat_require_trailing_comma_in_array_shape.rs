use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpdoc_parser::missing_shape_commas;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a comma after the last item of an array shape over several lines.
pub struct RequireTrailingCommaInArrayShape;

impl Fixer for RequireTrailingCommaInArrayShape {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\RequireTrailingCommaInArrayShapeSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/RequireTrailingCommaInArrayShapeSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let v = &s.at(i).value;
            if s.kind(i) != Kind::DocComment || !v.contains(&b'{') || !v.contains(&b'\n') {
                continue;
            }
            let commas = missing_shape_commas(v);
            if commas.is_empty() {
                continue;
            }
            let mut fixed = v.clone();
            for at in commas.into_iter().rev() {
                fixed.insert(at, b',');
            }
            s.set_value(i, fixed);
            changed = true;
        }
        changed
    }
}
