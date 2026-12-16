use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces characters that only look like ASCII ones in names.
pub struct NoHomoglyphNames;

impl Fixer for NoHomoglyphNames {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Naming\NoHomoglyphNamesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Naming/NoHomoglyphNamesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            let is_argument_name = || {
                s.next_meaningful(i)
                    .is_some_and(|next| s.is_named_argument_colon(next))
            };
            if t.value.is_ascii()
                || !matches!(t.kind, Kind::Variable | Kind::Ident)
                || (t.kind == Kind::Ident && is_argument_name())
            {
                continue;
            }
            if let Some(v) = to_ascii(&t.value) {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn to_ascii(name: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(name).ok()?;
    let replaced: String = name
        .chars()
        .map(|c| {
            let ascii = GLYPHS.iter().find(|(_, glyphs)| glyphs.contains(c));
            ascii.map_or(c, |&(ascii, _)| ascii)
        })
        .collect();
    (replaced != name).then_some(replaced)
}

const GLYPHS: &[(char, &str)] = &[
    ('0', "０"),
    ('1', "１"),
    ('2', "２"),
    ('3', "３"),
    ('4', "４"),
    ('5', "５"),
    ('6', "６"),
    ('7', "７"),
    ('8', "８"),
    ('9', "９"),
    ('A', "ΑАＡ"),
    ('B', "ʙΒВＢ"),
    ('C', "ϹСⅭＣ"),
    ('D', "ⅮＤ"),
    ('E', "ΕЕＥ"),
    ('F', "ϜＦ"),
    ('G', "ɢԌＧ"),
    ('H', "ʜΗНＨ"),
    ('I', "ΙІⅠＩ"),
    ('J', "ЈＪ"),
    ('K', "ΚКＫ"),
    ('L', "ʟⅬＬ"),
    ('M', "ΜМⅯＭ"),
    ('N', "ɴΝＮ"),
    ('O', "ΟОＯ"),
    ('P', "ΡРＰ"),
    ('Q', "Ｑ"),
    ('R', "ʀＲ"),
    ('S', "ЅＳ"),
    ('T', "ΤТＴ"),
    ('U', "Ｕ"),
    ('V', "ѴⅤＶ"),
    ('W', "Ｗ"),
    ('X', "ΧХⅩＸ"),
    ('Y', "ʏΥҮＹ"),
    ('Z', "ΖＺ"),
    ('_', "＿"),
    ('a', "ɑаａ"),
    ('b', "Ьｂ"),
    ('c', "ϲсⅽｃ"),
    ('d', "ԁⅾｄ"),
    ('e', "еｅ"),
    ('f', "ｆ"),
    ('g', "ɡｇ"),
    ('h', "һｈ"),
    ('i', "ɩіⅰｉ"),
    ('j', "јｊ"),
    ('k', "ｋ"),
    ('l', "ⅼｌ"),
    ('m', "ⅿｍ"),
    ('n', "ｎ"),
    ('o', "οоｏ"),
    ('p', "рｐ"),
    ('q', "ｑ"),
    ('r', "ｒ"),
    ('s', "ѕｓ"),
    ('t', "ｔ"),
    ('u', "ｕ"),
    ('v', "νѵⅴｖ"),
    ('w', "ѡｗ"),
    ('x', "хⅹｘ"),
    ('y', "уｙ"),
    ('z', "ｚ"),
];
