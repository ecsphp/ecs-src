use crate::calls::{
    arguments, clear_space_next_to, find_call, ident, is_constant_string, punct, relex, space,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "settype($a, 'int');" into "$a = (int) $a;".
pub struct SetTypeToCast;

impl Fixer for SetTypeToCast {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\SetTypeToCastFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/SetTypeToCastFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"settype")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut calls = Vec::new();
        let mut i = 1;
        while let Some(call) = find_call(s, b"settype", i, s.len()) {
            i = call.open + 1;
            calls.push(call);
        }
        let mut changed = false;
        for call in calls.into_iter().rev() {
            if let Some(close) = call.close
                && let Some((variable, cast)) = assignment(s, call.name, call.open, close)
            {
                let variable = s.at(variable).clone();
                for i in (call.open..=close).rev() {
                    if !s.at(i).is_trivia() {
                        s.clear_and_merge_space(i);
                    }
                }
                s.clear(call.name);
                let mut tokens = vec![variable.clone(), space(), punct(b"="), space()];
                if cast == b"null" {
                    tokens.push(ident(cast));
                } else {
                    tokens.extend([punct(cast), space(), variable]);
                }
                let last = call.name + tokens.len() - 1;
                s.insert_slice_at(call.name, tokens);
                clear_space_next_to(s, last, true);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

const CASTS: &[(&[u8], &[u8])] = &[
    (b"array", b"(array)"),
    (b"bool", b"(bool)"),
    (b"boolean", b"(bool)"),
    (b"double", b"(float)"),
    (b"float", b"(float)"),
    (b"int", b"(int)"),
    (b"integer", b"(int)"),
    (b"null", b"null"),
    (b"object", b"(object)"),
    (b"string", b"(string)"),
];

/// The variable and the cast, when the call is a statement with a known type.
fn assignment(
    s: &Stream,
    name: usize,
    open: usize,
    close: usize,
) -> Option<(usize, &'static [u8])> {
    let before = s.prev_meaningful(name)?;
    let is_statement = s.is_any_punct(Some(before), &[b";", b"{", b"}"])
        || (s.kind(before) == Kind::OpenTag && s.at(before).value != b"<?=");
    let variable = s.next_meaningful(open)?;
    let comma = s.next_meaningful(variable)?;
    let ty = s.next_meaningful(comma)?;
    let is_converted = is_statement
        && arguments(s, open, close).len() == 2
        && s.kind(variable) == Kind::Variable
        && s.at(variable).value != b"$"
        && s.is_punct(Some(comma), b",")
        && is_constant_string(s.at(ty))
        && s.is_any_punct(s.next_meaningful(ty), &[b",", b")"]);
    if !is_converted {
        return None;
    }
    let v = s.at(ty).value.to_ascii_lowercase();
    let name = &v[1..v.len() - 1];
    let (_, cast) = CASTS.iter().find(|(ty, _)| *ty == name)?;
    Some((variable, cast))
}
