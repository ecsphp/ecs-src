//! What sniffs that fix something report and leave to be fixed by hand, with the
//! errors that ECS itself gives.

use std::fs;
use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::json::Value;
use ecs_rust::rules::*;
use ecs_rust::runner::{RunOptions, find_errors, run};

fn found(f: Box<dyn Fixer>, src: &str) -> Vec<(usize, String)> {
    let errors = find_errors(&[f], src.as_bytes(), Path::new("a.php"));
    let code = |checker: &str| checker.rsplit('.').next().unwrap().to_string();
    errors.iter().map(|e| (e.line, code(&e.checker))).collect()
}

fn assert_finds(f: Box<dyn Fixer>, src: &str, want: &[(usize, &str)]) {
    let want: Vec<_> = want.iter().map(|&(l, c)| (l, c.to_string())).collect();
    assert_eq!(found(f, src), want);
}

#[test]
fn file_comment() {
    let rule = || Box::new(SquizFileCommentSniff);
    assert_finds(rule(), "<?php\n\nclass A {}\n", &[(1, "Missing")]);
    assert_finds(rule(), "<?php\n// a\n\n$a = 1;\n", &[(2, "WrongStyle")]);
    let src = "<?php\n\n/**\n * A.\n *\n * @author\n * @package b\n */\n$a = 1;\n";
    let want = [
        (1, "SpacingAfterOpen"),
        (6, "EmptyAuthorTag"),
        (6, "PackageTagOrder"),
        (7, "SubpackageTagOrder"),
        (8, "SpacingAfterComment"),
        (8, "MissingSubpackageTag"),
    ];
    assert_finds(rule(), src, &want);
}

#[test]
fn function_comment_options() {
    let src = "<?php\nclass A {\n    private function b() {}\n\n    /** {@inheritdoc} */\n    public function c($d) {}\n}\n";
    let sniff = |options: &str| {
        let options = Value::parse(options).unwrap();
        let sniff = SquizFunctionCommentSniff::default();
        Fixer::with_config(&sniff, &options).unwrap()
    };
    assert_finds(
        sniff("{}"),
        src,
        &[(3, "Missing"), (5, "MissingReturn"), (5, "MissingParamTag")],
    );
    assert_finds(
        sniff(r#"{"minimumVisibility": "protected", "skipIfInheritdoc": true}"#),
        src,
        &[],
    );
}

/// ECS clears the errors of a run that fixes something.
#[test]
fn lines_are_those_of_the_fixed_file() {
    let path = std::env::temp_dir().join(format!("ecs-rust-errors-{}.php", std::process::id()));
    fs::write(&path, "<?php\n/** @param int $a */\nfunction b($a) {}\n").unwrap();
    let options = RunOptions {
        write: false,
        diffs: false,
        indent: "    ",
        php: None,
    };
    let fixers: [Box<dyn Fixer>; 1] = [Box::new(DocCommentSniff)];
    let results = run(&fixers, std::slice::from_ref(&path), &options, &|| {});
    fs::remove_file(&path).unwrap();
    let results = results.unwrap();
    assert_eq!(results[0].applied_rules, [DocCommentSniff.name()]);
    let messages: Vec<_> = results[0]
        .errors
        .iter()
        .map(|e| (e.line, &*e.message))
        .collect();
    assert_eq!(messages, [(2, "Missing short description in doc comment")]);
}

#[test]
fn at_sign_alone_is_no_tag() {
    let src = "<?php\n/**\n * @ var Comment\n */\n";
    assert_finds(Box::new(DocCommentSniff), src, &[]);
}

#[test]
fn asymmetric_visibility_is_part_of_the_property() {
    let src = "<?php\nclass A {\n    /** @var int */\n    private(set) int $a;\n}\n";
    assert_finds(Box::new(VariableCommentSniff), src, &[]);
}
