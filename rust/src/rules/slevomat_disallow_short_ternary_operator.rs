use crate::calls::space;
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::Kind;
use crate::with_options::with_options;

/// "$a ?: $b" -> "$a ? $a : $b", when the condition is just a variable.
pub struct DisallowShortTernaryOperator;

impl Fixer for DisallowShortTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/DisallowShortTernaryOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "fixable": false leaves the short ternaries, as blink reports none.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let fixable = sniff_properties::bool(options, "fixable", true);
        with_options(DisallowShortTernaryOperator, fixable, |&fixable, s| {
            fixable && DisallowShortTernaryOperator.fix(s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut found: Vec<(usize, usize)> = ternaries(s)
            .into_iter()
            .filter(|&(question, colon)| s.next_meaningful(question) == Some(colon))
            .filter_map(|(question, _)| Some((question, s.prev_meaningful(question)?)))
            .filter(|&(_, variable)| s.kind(variable) == Kind::Variable && starts(s, variable))
            .collect();
        found.sort_unstable();
        for &(question, variable) in found.iter().rev() {
            let tokens = vec![space(), s.at(variable).clone(), space()];
            s.insert_slice_at(question + 1, tokens);
        }
        !found.is_empty()
    }
}

/// Nothing of the condition is before the token at i.
fn starts(s: &Stream, i: usize) -> bool {
    let p = s.prev_meaningful(i);
    p.is_some_and(|p| is_assignment(s.at(p)) || s.kind(p) == Kind::OpenTag)
        || s.is_any_punct(p, &[b"(", b"[", b"{", b"}", b",", b";", b"=>"])
        || s.is_any_keyword(
            p,
            &[b"return", b"echo", b"print", b"throw", b"yield", b"case"],
        )
}
