//! Runs the type hint rules on the fixtures of Slevomat in blink's test data
//! that use the default options, where the ".fixed.php" files hold what ECS
//! makes of them.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

/// The rule, the fixture and the name of its expected output.
const CASES: &[(&dyn Fixer, &str, &str)] = &[
    (
        &ClassConstantTypeHint,
        "TypeHints/classConstantTypeHintNativeNoErrors",
        "TypeHints/classConstantTypeHintNativeNoErrors.c2",
    ),
    (
        &ClassConstantTypeHint,
        "TypeHints/classConstantTypeHintNativeErrors",
        "TypeHints/classConstantTypeHintNativeErrors",
    ),
    (
        &ClassConstantTypeHint,
        "TypeHints/classConstantTypeHintBackedEnum",
        "TypeHints/classConstantTypeHintBackedEnum",
    ),
    (
        &PropertyTypeHint,
        "TypeHints/propertyTypeHintModifiersErrors",
        "TypeHints/propertyTypeHintModifiersErrors",
    ),
    (
        &ReturnTypeHint,
        "TypeHints/returnTypeHintWithNullTrueFalseErrors",
        "TypeHints/returnTypeHintWithNullTrueFalseErrors",
    ),
];

fn fix(f: &dyn Fixer, src: &[u8]) -> String {
    let mut s = Stream::from_source(src);
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn fixes_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    for (f, file, expected) in CASES {
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        // there is none when nothing changes
        let want = std::fs::read(dir.join(format!("{expected}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        assert_eq!(fix(*f, &src), want, "{file}");
    }
}
