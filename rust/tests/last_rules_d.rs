//! Slevomat ForbiddenAnnotations and ForbiddenComments on the fixtures of
//! blink's test data, with their options; the expected code comes from blink.

use std::path::Path;

use ecs_rust::config::default_fixers;
use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

const ANNOTATIONS: &str = r"SlevomatCodingStandard\Sniffs\Commenting\ForbiddenAnnotationsSniff";
const COMMENTS: &str = r"SlevomatCodingStandard\Sniffs\Commenting\ForbiddenCommentsSniff";

const CASES: &[(&str, &str, &str)] = &[
    (
        ANNOTATIONS,
        "Commenting/noForbiddenAnnotations",
        r#"{"forbiddenAnnotations": ["@see", "@throws"]}"#,
    ),
    (
        ANNOTATIONS,
        "Commenting/forbiddenAnnotations",
        r#"{"forbiddenAnnotations": ["@see", "@throws", "@Route"]}"#,
    ),
    (
        COMMENTS,
        "Commenting/noForbiddenComments",
        r#"{"forbiddenCommentPatterns": ["~Foo\\d+~", "~Not comment\\.~"]}"#,
    ),
    (
        COMMENTS,
        "Commenting/forbiddenComments",
        r#"{"forbiddenCommentPatterns": ["~Created by PhpStorm\\.~", "~(\\S+\\s+)?Constructor\\.~", "~(blah){3}~"]}"#,
    ),
];

fn fix(class: &str, config: &str, code: &[u8]) -> (String, bool) {
    let json = format!(
        r#"{{"rules": [{{"class": "{}", "config": {config}}}]}}"#,
        class.replace('\\', "\\\\")
    );
    let config = read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    let mut s = Stream::from_source(code);
    let mut changed = false;
    for fixer in &config.fixers {
        changed |= fixer.fix(&mut s);
        s.clear_empty_tokens();
    }
    (String::from_utf8(s.render()).unwrap(), changed)
}

#[test]
fn fixes_like_blink() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../blink/internal/fixer/rules/testdata/slevomat");
    for (class, file, config) in CASES {
        let src = std::fs::read(dir.join(format!("{file}.php"))).unwrap();
        let want = std::fs::read(dir.join(format!("{file}.fixed.php")));
        let want = String::from_utf8(want.unwrap_or_else(|_| src.clone())).unwrap();
        let (got, changed) = fix(class, config, &src);
        assert_eq!(got, want, "{file}");
        assert_eq!(changed, src != want.as_bytes(), "{file}");
    }
}

#[test]
fn does_nothing_by_default() {
    let src = "<?php\n/**\n * Created by PhpStorm.\n * @see Foo\n */\nclass A {}\n";
    for name in [ANNOTATIONS, COMMENTS] {
        let rule = default_fixers()
            .into_iter()
            .find(|f| f.name() == name)
            .unwrap();
        let mut s = Stream::from_source(src.as_bytes());
        assert!(!rule.fix(&mut s), "{name}");
    }
}

#[test]
fn removes_the_last_annotation() {
    let src = "<?php\n\n/**\n * @see Foo\n */\nclass A {}\n";
    let (got, _) = fix(
        ANNOTATIONS,
        r#"{"forbiddenAnnotations": ["@see"]}"#,
        src.as_bytes(),
    );
    assert_eq!(got, "<?php\n\nclass A {}\n");
}

#[test]
fn an_invalid_pattern_fixes_nothing() {
    let src = "<?php\n/**\n * Foo.\n */\nclass A {}\n";
    let config = r#"{"forbiddenCommentPatterns": ["~Foo~", "~(?=x)~"]}"#;
    let (got, changed) = fix(COMMENTS, config, src.as_bytes());
    assert!(!changed);
    assert_eq!(got, src);
}

#[test]
fn perl_classes_are_ascii_like_go() {
    let src = "<?php\n/**\n * Foo١ bar.\n * Foo1 baz.\n */\nclass A {}\n";
    let config = r#"{"forbiddenCommentPatterns": ["~Foo\\d \\w+\\.~"]}"#;
    let (got, _) = fix(COMMENTS, config, src.as_bytes());
    assert_eq!(got, "<?php\n/**\n * Foo١ bar.\n *\n */\nclass A {}\n");
}
