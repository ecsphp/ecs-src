use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{fix_test_bodies, providers};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes data providers that do not use $this static, with force the others too.
#[derive(Clone, Copy, Default)]
pub struct PhpUnitDataProviderStatic {
    pub force: bool,
}

impl Fixer for PhpUnitDataProviderStatic {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderStaticFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDataProviderStaticFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("force").and_then(Value::as_bool) {
            f.force = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let force = self.force;
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            for provider in providers(s, open, close).iter().rev() {
                let function = s
                    .prev_meaningful(provider.name)
                    .filter(|&i| s.is_keyword(Some(i), b"function"));
                if let Some(function) = function
                    && !is_static(s, function)
                    && (force || !uses_this(s, provider.name))
                {
                    let tokens = vec![Token::new(Kind::Keyword, b"static"), space()];
                    s.insert_slice_at(function, tokens);
                    changed = true;
                }
            }
            changed
        })
    }
}

fn uses_this(s: &Stream, name: usize) -> bool {
    let body = s
        .next_punct(name, &[b"{"])
        .and_then(|open| Some(open..s.match_forward(open)?));
    body.is_some_and(|mut body| body.any(|i| s.at(i).is(Kind::Variable, b"$this")))
}

fn is_static(s: &Stream, function: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"final",
        b"abstract",
        b"readonly",
    ];
    let mut before = s.prev_non_whitespace(function);
    while let Some(i) =
        before.filter(|&i| s.kind(i) == Kind::Comment || s.is_any_keyword(Some(i), MODIFIERS))
    {
        before = s.prev_non_whitespace(i);
    }
    s.is_keyword(before, b"static")
}
