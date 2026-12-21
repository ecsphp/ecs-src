//! Runs DocCommentSpacing and FullyQualifiedClassNameInAnnotation on the
//! fixtures of Slevomat in blink's test data that use the default options.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

const CASES: &[(&dyn Fixer, &str)] = &[
    (
        &FullyQualifiedClassNameInAnnotation,
        "Namespaces/fullyQualifiedClassNameInAnnotationNoErrors",
    ),
    (
        &FullyQualifiedClassNameInAnnotation,
        "Namespaces/fullyQualifiedClassNameInAnnotationErrors",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingEmptyDocComment",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingInvalidDocComment",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingInlineDocComment",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingDocCommentAtTheBeginningOfFile",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingOneLineDocComment",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingDefaultSettingsNoErrors",
    ),
    (
        &DocCommentSpacing,
        "Commenting/docCommentSpacingDefaultSettingsErrors",
    ),
];

fn fix(f: &dyn Fixer, src: &[u8]) -> (String, bool) {
    let mut s = Stream::from_source(src);
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    (String::from_utf8(s.render()).unwrap(), changed)
}

#[test]
fn fixes_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    for (f, file) in CASES {
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        // there is none when nothing changes
        let want = std::fs::read(dir.join(format!("{file}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        let (got, changed) = fix(*f, &src);
        assert_eq!(got, want, "{file}");
        assert_eq!(changed, src != want.as_bytes(), "{file}");
    }
}

#[test]
fn spacing_is_stable() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    let file = "Commenting/docCommentSpacingDefaultSettingsErrors.fixed.php";
    let src = std::fs::read(dir.join(file)).unwrap();
    let (got, changed) = fix(&DocCommentSpacing, &src);
    assert!(!changed, "{file}");
    assert_eq!(got.as_bytes(), src.as_slice());
}
