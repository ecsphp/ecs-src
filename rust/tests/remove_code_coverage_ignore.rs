//! RemoveCodeCoverageIgnore on the fixtures of the PHP fixer, input above
//! "-----", what ECS makes of it below; a fixture without it stays as it is.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::RemoveCodeCoverageIgnore;
use ecs_rust::stream::Stream;

fn fix(src: &[u8]) -> (String, bool) {
    let f = RemoveCodeCoverageIgnore;
    let mut s = Stream::from_source(src);
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    (String::from_utf8(s.render()).unwrap(), changed)
}

#[test]
fn fixes_like_ecs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../packages/coding-standard/tests/Fixer/Commenting/RemoveCodeCoverageIgnoreFixer/Fixture",
    );
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".php.inc"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    for file in files {
        let content = std::fs::read_to_string(&file).unwrap();
        let (src, want) = match content.split_once("-----\n") {
            Some((src, want)) => (src, want),
            None => (content.as_str(), content.as_str()),
        };
        let (got, changed) = fix(src.as_bytes());
        assert_eq!(got, want, "{}", file.display());
        assert_eq!(changed, src != want, "{}", file.display());
    }
}

#[test]
fn keeps_blank_lines_above_a_group_import_brace() {
    let src = "<?php\nuse A\\{\n    B,\n\n    // @codeCoverageIgnore\n};\n";
    let (got, _) = fix(src.as_bytes());
    assert_eq!(got, "<?php\nuse A\\{\n    B,\n\n};\n");
}

#[test]
fn keeps_a_single_line_docblock() {
    let src = "<?php\n/** @codeCoverageIgnore */\nfunction a() {}\n";
    let (got, changed) = fix(src.as_bytes());
    assert_eq!(got, src);
    assert!(!changed);
}

#[test]
fn removes_a_block_comment_and_its_line() {
    let src = "<?php\nfoo();\n/* @codeCoverageIgnoreEnd */\nbar();\n";
    let (got, _) = fix(src.as_bytes());
    assert_eq!(got, "<?php\nfoo();\nbar();\n");
}

#[test]
fn keeps_longer_tags() {
    let src = "<?php\n// @codeCoverageIgnoreStartHere\n# @codeCoverageIgnored\nfoo();\n";
    let (got, changed) = fix(src.as_bytes());
    assert_eq!(got, src);
    assert!(!changed);
}

/// (source, what the PHP fixer makes of it)
const EDGE_CASES: &[(&str, &str)] = &[
    (
        "<?php\nclass A {\n    public int $a {\n        get => 1;\n\n        // @codeCoverageIgnore\n    }\n}\n",
        "<?php\nclass A {\n    public int $a {\n        get => 1;\n\n    }\n}\n",
    ),
    (
        "<?php\n$o->{\n  $a\n\n  // @codeCoverageIgnore\n};\n",
        "<?php\n$o->{\n  $a\n\n};\n",
    ),
    (
        "<?php\n/**\n * Foo @codeCoverageIgnoreX\n *\n */\nfunction a() {}\n",
        "<?php\n/**\n * Foo @codeCoverageIgnoreX\n */\nfunction a() {}\n",
    ),
    (
        "<?php\nif (1) {\n    a();\n\n\n    /** @codeCoverageIgnore\n     */\n}\n",
        "<?php\nif (1) {\n    a();\n\n\n    /** @codeCoverageIgnore\n     */\n}\n",
    ),
    (
        "<?php\nfoo(); /* @codeCoverageIgnore */ bar();\n",
        "<?php\nfoo(); bar();\n",
    ),
    ("<?php\n  // @codeCoverageIgnore\n", "<?php\n\n"),
    ("<?php\n#@codeCoverageIgnore-x\n$a;\n", "<?php\n\n$a;\n"),
    (
        "<?php\n$a; // @codeCoverageIgnore   \n$b;\n",
        "<?php\n$a;   \n$b;\n",
    ),
];

#[test]
fn fixes_edge_cases_like_ecs() {
    for (src, want) in EDGE_CASES {
        assert_eq!(fix(src.as_bytes()).0, *want, "{src:?}");
    }
}
