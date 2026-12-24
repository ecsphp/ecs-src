use crate::class_like::{Member, MemberKind, ModifierRole, members, modifier_role};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Adds the visibility of constants, properties and methods, and orders their modifiers.
pub struct ModifierKeywords;

impl Fixer for ModifierKeywords {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/ModifierKeywordsFixer.php")
    }

    fn priority(&self) -> i32 {
        56
    }

    /// "elements": the members to fix, of "const", "property" and "method".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let elements = config.get("elements").and_then(Value::as_strings);
        let options = elements.map_or([true; 3], |e| {
            ["const", "property", "method"].map(|kind| e.contains(&kind))
        });
        with_options(ModifierKeywords, options, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&[true; 3], s)
    }
}

/// enabled: whether constants, properties and methods are fixed.
pub(super) fn fix_with(&[constants, properties, methods]: &[bool; 3], s: &mut Stream) -> bool {
    let mut changed = false;
    for member in members(s).into_iter().rev() {
        let enabled = match member.kind {
            MemberKind::Const => constants,
            MemberKind::Property | MemberKind::PromotedProperty => properties,
            MemberKind::Method => methods,
        };
        if enabled {
            changed |= fix_member(s, member);
        }
    }
    s.clear_empty_tokens();
    changed
}

fn fix_member(s: &mut Stream, member: Member) -> bool {
    let is_property = matches!(
        member.kind,
        MemberKind::Property | MemberKind::PromotedProperty
    );
    // the first token of each role
    let mut roles: Vec<(ModifierRole, usize)> = Vec::new();
    let mut prev = s.prev_meaningful(member.index);
    while let Some((p, role)) = prev.and_then(|p| Some((p, modifier_role(s, p, is_property)?))) {
        roles.retain(|known| known.0 != role);
        roles.push((role, p));
        prev = s.prev_meaningful(p);
    }
    // the second property of "public $a, $b"
    if member.kind == MemberKind::Property && s.is_punct(prev, b",") {
        return false;
    }
    let find = |role| {
        roles
            .iter()
            .find(|known| known.0 == role)
            .map(|known| known.1)
    };

    let mut at = find(ModifierRole::Type).unwrap_or(member.index);
    let mut changed = false;
    let scope = find(ModifierRole::Static).or(find(ModifierRole::Readonly));
    for modifier in [scope, find(ModifierRole::SetVisibility)]
        .into_iter()
        .flatten()
    {
        changed |= place_before(s, modifier, &mut at);
    }
    if let Some(visibility) = find(ModifierRole::Visibility) {
        if s.is_keyword(Some(visibility), b"var") {
            s.set_value(visibility, b"public");
            changed = true;
        }
        changed |= place_before(s, visibility, &mut at);
    } else {
        let public = vec![
            Token::new(Kind::Keyword, b"public"),
            Token::new(Kind::Whitespace, b" "),
        ];
        s.insert_slice_at(at, public);
        changed = true;
    }
    if let Some(modifier) = find(ModifierRole::Inheritance) {
        changed |= place_before(s, modifier, &mut at);
    }
    changed
}

/// Moves the modifier right before at, unless it is there. Then at is the modifier.
fn place_before(s: &mut Stream, modifier: usize, at: &mut usize) -> bool {
    let is_before =
        modifier + 2 == *at || (modifier + 3 == *at && s.is_punct(Some(modifier + 2), b"&"));
    if is_before && s.at(modifier + 1).value == b" " {
        *at = modifier;
        return false;
    }
    let moved = vec![s.at(modifier).clone(), Token::new(Kind::Whitespace, b" ")];
    s.insert_slice_at(*at, moved);
    s.clear(modifier);
    if s.kind(modifier + 1) == Kind::Whitespace {
        s.clear(modifier + 1);
    }
    true
}
