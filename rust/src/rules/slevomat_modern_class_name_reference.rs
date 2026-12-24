use crate::calls::{called_as, is_global_call, is_name, relex};
use crate::class_like::{body_open, owners};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Uses "::class" for __CLASS__, get_class(), get_parent_class() and get_called_class().
pub struct ModernClassNameReference;

impl Fixer for ModernClassNameReference {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ModernClassNameReferenceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "enableOnObjects": also "get_class($object)" -> "$object::class".
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let on_objects = sniff_properties::bool(options, "enableOnObjects", true);
        with_options(ModernClassNameReference, on_objects, |&on_objects, s| {
            fix_with(on_objects, s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(true, s)
    }
}

fn fix_with(on_objects: bool, s: &mut Stream) -> bool {
    let is_class_constant =
        |&i: &usize| s.at(i).value.eq_ignore_ascii_case(b"__CLASS__") && !is_name(s, i);
    let constants: Vec<usize> = (0..s.len())
        .filter(|&i| s.kind(i) == Kind::Ident)
        .filter(is_class_constant)
        .collect();
    let calls: Vec<usize> = [&b"get_class"[..], b"get_parent_class", b"get_called_class"]
        .iter()
        .flat_map(|name| called_as(s, name))
        .filter(|&i| is_global_call(s, i))
        .collect();
    if constants.is_empty() && calls.is_empty() {
        return false;
    }
    let owners = owners(s);
    let mut edits: Vec<(usize, usize, Vec<u8>)> = constants
        .into_iter()
        .filter(|&i| owners[i].is_some())
        .map(|i| (i, i, b"self::class".to_vec()))
        .collect();
    edits.extend(
        calls
            .into_iter()
            .filter_map(|i| replace_call(s, i, owners[i], on_objects)),
    );
    let changed = !edits.is_empty();
    for (start, end, value) in edits {
        (start + 1..=end).for_each(|i| s.clear(i));
        s.set_value(start, value);
    }
    if changed {
        relex(s);
    }
    changed
}

/// The first and the last token of the call, and what it becomes. Only code of
/// a class can use self, static or parent.
fn replace_call(
    s: &Stream,
    name: usize,
    class: Option<usize>,
    on_objects: bool,
) -> Option<(usize, usize, Vec<u8>)> {
    let open = s.next_meaningful(name)?;
    let close = s.match_forward(open)?;
    let argument = s.next_meaningful(open).filter(|&i| i != close);
    let is_variable = argument
        .is_some_and(|i| s.kind(i) == Kind::Variable && s.next_meaningful(i) == Some(close));
    let argument = argument.map(|i| s.at(i).value.as_slice());
    let is_this = is_variable && argument.is_some_and(|v| v.eq_ignore_ascii_case(b"$this"));
    let value = match s.at(name).value.to_ascii_lowercase().as_slice() {
        b"get_class" => match argument {
            None => class.map(|_| b"self::class".to_vec())?,
            Some(_) if is_this => class.map(|_| b"static::class".to_vec())?,
            Some(v) => (on_objects && is_variable).then(|| [v, b"::class"].concat())?,
        },
        b"get_parent_class" => {
            let class = class.filter(|&class| has_parent(s, class))?;
            let is_final = s.is_keyword(s.prev_meaningful(class), b"final");
            (argument.is_none() || is_this && is_final).then(|| b"parent::class".to_vec())?
        }
        _ => class.map(|_| b"static::class".to_vec())?,
    };
    let slash = s
        .prev_meaningful(name)
        .filter(|&i| s.is_punct(Some(i), b"\\"));
    Some((slash.unwrap_or(name), close, value))
}

/// A class without a parent has no parent::class.
fn has_parent(s: &Stream, class: usize) -> bool {
    s.is_keyword(Some(class), b"class")
        && body_open(s, class)
            .is_some_and(|open| (class..open).any(|i| s.is_keyword(Some(i), b"extends")))
}
