use crate::calls::{relex, space};
use crate::class_like::{MemberKind, ModifierRole, body_members, body_open, modifier_role};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Makes final classes readonly when all their properties are, and drops
/// readonly from the properties of a readonly class.
pub struct ReadonlyClass;

impl Fixer for ReadonlyClass {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ReadonlyClassSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let options = Options {
            enable: sniff_properties::bool(options, "enable", true),
            allow_non_final: sniff_properties::bool(options, "allowNonFinalClasses", false),
            ignore_traits: sniff_properties::bool(options, "ignoreTraits", false),
        };
        with_options(ReadonlyClass, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let options = Options {
            enable: true,
            allow_non_final: false,
            ignore_traits: false,
        };
        fix_with(&options, s)
    }
}

struct Options {
    enable: bool,
    allow_non_final: bool,
    ignore_traits: bool,
}

fn fix_with(options: &Options, s: &mut Stream) -> bool {
    if !options.enable {
        return false;
    }
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if !s.is_keyword(Some(i), b"class") || s.is_member_name(i) || s.is_anonymous_class(i) {
            continue;
        }
        let Some(open) = body_open(s, i) else {
            continue;
        };
        let modifiers = properties(s, open);
        let is_readonly = has_modifier(s, i, b"readonly");
        let can_be = !modifiers.is_empty()
            && modifiers.iter().all(Option::is_some)
            && can_be_readonly(s, i, open, options);
        if !is_readonly && !can_be {
            continue;
        }
        for modifier in modifiers.into_iter().flatten() {
            remove_readonly(s, modifier);
            changed = true;
        }
        if !is_readonly {
            s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"readonly"), space()]);
        }
    }
    if changed {
        relex(s);
    }
    changed
}

/// For each property its "readonly", if it has one.
fn properties(s: &Stream, open: usize) -> Vec<Option<usize>> {
    let is_property = |kind| matches!(kind, MemberKind::Property | MemberKind::PromotedProperty);
    body_members(s, open)
        .into_iter()
        .filter(|member| is_property(member.kind))
        .map(|member| role_before(s, member.index, ModifierRole::Readonly))
        .collect()
}

fn role_before(s: &Stream, property: usize, wanted: ModifierRole) -> Option<usize> {
    let mut prev = s.prev_meaningful(property);
    while let Some((p, role)) = prev.and_then(|p| Some((p, modifier_role(s, p, true)?))) {
        if role == wanted {
            return Some(p);
        }
        prev = s.prev_meaningful(p);
    }
    None
}

/// A property without other modifiers is public, and needs one to stay valid.
fn remove_readonly(s: &mut Stream, readonly: usize) {
    const MODIFIERS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"public(set)",
        b"protected(set)",
        b"private(set)",
    ];
    let has_visibility = s.is_any_keyword(s.prev_meaningful(readonly), MODIFIERS)
        || s.is_any_keyword(s.next_meaningful(readonly), MODIFIERS);
    if !has_visibility {
        s.set_value(readonly, b"public");
        return;
    }
    s.clear(readonly);
    if s.kind(readonly + 1) == Kind::Whitespace {
        s.clear(readonly + 1);
    }
}

fn has_modifier(s: &Stream, class: usize, modifier: &[u8]) -> bool {
    let mut prev = s.prev_meaningful(class);
    while let Some(p) =
        prev.filter(|_| s.is_any_keyword(prev, &[b"final", b"abstract", b"readonly"]))
    {
        if s.is_keyword(prev, modifier) {
            return true;
        }
        prev = s.prev_meaningful(p);
    }
    false
}

/// A readonly class has no parent, traits or dynamic properties that are not.
fn can_be_readonly(s: &Stream, class: usize, open: usize, options: &Options) -> bool {
    let close = s.match_forward(open).unwrap_or(open);
    let mut uses_trait = false;
    let mut j = open + 1;
    while j < close {
        if s.is_punct(Some(j), b"{") {
            j = s.match_forward(j).unwrap_or(j);
        }
        uses_trait |= s.is_keyword(Some(j), b"use");
        j += 1;
    }
    let start = (0..class)
        .rev()
        .find(|&j| s.is_any_punct(Some(j), &[b";", b"{", b"}"]) || s.kind(j) == Kind::OpenTag)
        .unwrap_or(0);
    let allows_dynamic = (start..class).any(|j| {
        let name = &s.at(j).value;
        name.eq_ignore_ascii_case(b"AllowDynamicProperties")
    });
    (options.allow_non_final || has_modifier(s, class, b"final"))
        && !has_modifier(s, class, b"abstract")
        && !(uses_trait && !options.ignore_traits)
        && !allows_dynamic
        && !(class..open).any(|j| s.is_keyword(Some(j), b"extends"))
}
