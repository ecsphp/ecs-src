use super::fix_modes;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Opens files in binary mode: the flags of fopen() have a "b" and no "t".
/// Without b_mode the "b" goes too.
#[derive(Clone, Copy)]
pub struct FopenFlags {
    pub b_mode: bool,
}

impl Default for FopenFlags {
    fn default() -> Self {
        FopenFlags { b_mode: true }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(b_mode) = options.get("b_mode").and_then(Value::as_bool) {
            f.b_mode = b_mode;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_modes(s, |mode| {
            let mut flags: Vec<u8> = mode.iter().copied().filter(|&c| c != b't').collect();
            if !self.b_mode {
                flags.retain(|&c| c != b'b');
            } else if !flags.contains(&b'b') {
                flags.push(b'b');
            }
            flags
        })
    }
}
