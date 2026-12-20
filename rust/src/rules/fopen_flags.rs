use super::fix_modes;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Opens files in binary mode: the flags of fopen() have a "b" and no "t".
pub struct FopenFlags;

impl Fixer for FopenFlags {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\FopenFlagsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/FopenFlagsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_modes(s, |mode| {
            let mut flags: Vec<u8> = mode.iter().copied().filter(|&c| c != b't').collect();
            if !flags.contains(&b'b') {
                flags.push(b'b');
            }
            flags
        })
    }
}
