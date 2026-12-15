use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{is_own_call, test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses the new names of renamed assertions.
pub struct PhpUnitAssertNewNames;

impl Fixer for PhpUnitAssertNewNames {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitAssertNewNamesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitAssertNewNamesFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            for i in open..close {
                if s.kind(i) == Kind::Ident
                    && let Some(name) = new_name(&s.at(i).value)
                    && is_own_call(s, i)
                {
                    s.set_value(i, name);
                    changed = true;
                }
            }
        }
        changed
    }
}

fn new_name(name: &[u8]) -> Option<&'static [u8]> {
    const NAMES: &[(&[u8], &[u8])] = &[
        (b"assertNotIsReadable", b"assertIsNotReadable"),
        (b"assertNotIsWritable", b"assertIsNotWritable"),
        (b"assertDirectoryNotExists", b"assertDirectoryDoesNotExist"),
        (b"assertFileNotExists", b"assertFileDoesNotExist"),
        (
            b"assertDirectoryNotIsReadable",
            b"assertDirectoryIsNotReadable",
        ),
        (
            b"assertDirectoryNotIsWritable",
            b"assertDirectoryIsNotWriteable",
        ),
        (b"assertFileNotIsReadable", b"assertFileIsNotReadable"),
        (b"assertFileNotIsWritable", b"assertFileIsNotWriteable"),
        (b"assertRegExp", b"assertMatchesRegularExpression"),
        (b"assertNotRegExp", b"assertDoesNotMatchRegularExpression"),
    ];
    let mut names = NAMES.iter();
    names
        .find(|(old, _)| name.eq_ignore_ascii_case(old))
        .map(|&(_, new)| new)
}
