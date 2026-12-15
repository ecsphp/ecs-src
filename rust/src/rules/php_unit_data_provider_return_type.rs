use crate::calls::{ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{providers, test_bodies};
use crate::stream::Stream;

/// Gives data providers the return type "iterable".
pub struct PhpUnitDataProviderReturnType;

impl Fixer for PhpUnitDataProviderReturnType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderReturnTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDataProviderReturnTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        9
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s).into_iter().rev() {
            for provider in providers(s, open, close).iter().rev() {
                changed |= return_iterable(s, provider.name).is_some();
            }
        }
        changed
    }
}

fn return_iterable(s: &mut Stream, name: usize) -> Option<()> {
    let parameters_end = s.match_forward(s.next_punct(name, &[b"("])?)?;
    let colon = s.next_meaningful(parameters_end);
    if !s.is_punct(colon, b":") {
        let tokens = vec![punct(b":"), space(), ident(b"iterable")];
        s.insert_slice_at(parameters_end + 1, tokens);
        return Some(());
    }
    let start = s.next_meaningful(colon?)?;
    let end = s.prev_meaningful(s.next_punct(parameters_end, &[b"{", b";"])?)?;
    if end < start || (start == end && s.at(start).value == b"iterable") {
        return None;
    }
    s.replace_range(start, end, vec![ident(b"iterable")]);
    Some(())
}
