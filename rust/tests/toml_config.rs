//! blink.toml, the config written by hand.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use ecs_rust::toml_config::read;

const CONFIG: &str = r#"
[other-tool]
paths = ["lib"]

[ecs]
paths = ["src"]
skip = ["src/legacy"]

rules = [
    # a comment
    'PhpCsFixer\Fixer\Whitespace\NoTrailingWhitespaceFixer',
]

[ecs.configured-rules.'PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer']
elements = ["method", "property"]
"#;

const CODE: &str = "<?php\nclass A\n{\n    const X = 1; \n    var $a;\n}\n";
const FIXED: &str = "<?php\nclass A\n{\n    const X = 1;\n    public $a;\n}\n";

fn error(toml: &str) -> String {
    read(toml).err().expect("the config is refused")
}

fn project(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src/legacy")).unwrap();
    fs::write(dir.join("src/a.php"), CODE).unwrap();
    fs::write(dir.join("src/legacy/b.php"), CODE).unwrap();
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ecs-rust"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn reads_paths_skip_and_rules() {
    let config = read(CONFIG).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config.paths, [PathBuf::from("src")]);
    assert_eq!(config.skip, ["src/legacy"]);
    assert_eq!(config.indent, "    ");
    assert_eq!(config.fixers.len(), 2);
    assert!(config.ignored_options.is_empty());
}

#[test]
fn reads_indent() {
    let config = read(&CONFIG.replace("[ecs]\n", "[ecs]\nindent = \"\\t\"\n"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config.indent, "\t");
}

#[test]
fn refuses_mistakes() {
    assert!(error("[ecs]\nrule = []").contains("unknown key \"rule\""));
    assert!(error("[ecs]\nrules = ['Typo']").contains("unknown rule \"Typo\""));
    assert!(error("[ecs]\nrules = 'Typo'").contains("must be an array of strings"));
    assert!(error("[ecs]\npaths = ['src']").contains("no rules"));
    assert!(error("rules = []").contains("no [ecs] table"));
    assert!(error("rules = [").contains("TOML parse error"));

    let twice = CONFIG.replace(
        "    # a comment",
        r"    'PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer',",
    );
    assert!(error(&twice).contains("in both"));
}

#[test]
fn is_loaded_from_the_current_directory() {
    let dir = project("toml_loaded");
    fs::write(dir.join("blink.toml"), CONFIG).unwrap();

    let output = run(&dir, &["--fix"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fs::read_to_string(dir.join("src/a.php")).unwrap(), FIXED);
    assert_eq!(
        fs::read_to_string(dir.join("src/legacy/b.php")).unwrap(),
        CODE
    );
}

#[test]
fn gives_way_to_a_config_option() {
    let dir = project("toml_ignored");
    fs::write(dir.join("blink.toml"), "broken").unwrap();
    fs::write(
        dir.join("ecs.json"),
        r#"{"paths": ["src"], "rules": [{"class": "PhpCsFixer\\Fixer\\Whitespace\\NoTrailingWhitespaceFixer"}]}"#,
    )
    .unwrap();

    assert!(
        run(&dir, &["--ecs-config", "ecs.json", "--fix"])
            .status
            .success()
    );
    assert_eq!(run(&dir, &[]).status.code(), Some(2));
}
