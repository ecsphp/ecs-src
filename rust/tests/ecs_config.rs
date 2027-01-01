use std::path::Path;

use ecs_rust::ecs_config::read;
use ecs_rust::runner::find_errors;
use ecs_rust::stream::Stream;

const ARRAY_SYNTAX: &str = r"PhpCsFixer\\Fixer\\ArrayNotation\\ArraySyntaxFixer";

fn names(json: &str) -> Vec<&'static str> {
    read(json)
        .unwrap()
        .fixers
        .iter()
        .map(|f| f.name())
        .collect()
}

#[test]
fn reads_paths_rules_and_skips() {
    let json = format!(
        r#"{{
            "paths": ["src", "tests"],
            "indent": "    ",
            "rules": [
                {{"class": "PhpCsFixer\\Fixer\\Operator\\LogicalOperatorsFixer", "config": {{}}}},
                {{"class": "PhpCsFixer\\Fixer\\Strict\\StrictComparisonFixer", "config": []}},
                {{"class": "{ARRAY_SYNTAX}", "config": {{}}}},
                {{"class": "Foo\\BarFixer", "config": {{}}}}
            ],
            "skips": [
                {{"path": "*/Fixture/*"}},
                {{"paths": ["vendor"]}},
                {{"class": "{ARRAY_SYNTAX}"}}
            ]
        }}"#
    );
    let config = read(&json).unwrap();
    assert_eq!(config.paths, [Path::new("src"), Path::new("tests")]);
    assert_eq!(config.skip, ["*/Fixture/*", "vendor"]);
    assert_eq!(config.unsupported, [r"Foo\BarFixer"]);
    let names: Vec<_> = config.fixers.iter().map(|f| f.name()).collect();
    assert_eq!(
        names,
        [
            r"PhpCsFixer\Fixer\Strict\StrictComparisonFixer",
            r"PhpCsFixer\Fixer\Operator\LogicalOperatorsFixer",
        ]
    );
}

#[test]
fn options_a_rule_does_not_take_are_reported() {
    let json = r#"{"rules": [{"class": "PhpCsFixer\\Fixer\\Strict\\StrictComparisonFixer", "config": {"foo": true}}]}"#;
    let config = read(json).unwrap();
    assert_eq!(
        config.ignored_options,
        [r"PhpCsFixer\Fixer\Strict\StrictComparisonFixer: foo"]
    );
    assert_eq!(config.fixers.len(), 1);
}

#[test]
fn a_value_only_php_knows_is_reported() {
    let json = r#"{"rules": [{
        "class": "PhpCsFixer\\Fixer\\Comment\\HeaderCommentFixer",
        "config": {"header": "a", "validator": "/(?=a)/"}
    }]}"#;
    assert_eq!(
        read(json).unwrap().ignored_options,
        [r"PhpCsFixer\Fixer\Comment\HeaderCommentFixer: validator"]
    );
}

#[test]
fn deprecated_names() {
    let json = r#"{"rules": [
        {"class": "PhpCsFixer\\Fixer\\Operator\\NewWithBracesFixer", "config": {}},
        {"class": "PhpCsFixer\\Fixer\\Operator\\NewWithParenthesesFixer", "config": {}},
        {"class": "PhpCsFixer\\Fixer\\ArrayNotation\\NoTrailingCommaInSinglelineArrayFixer", "config": {}},
        {"class": "PhpCsFixer\\Fixer\\Basic\\NoTrailingCommaInSinglelineFixer", "config": {}}
    ]}"#;
    let names = names(json);
    assert_eq!(
        names
            .iter()
            .filter(|n| n.ends_with(r"\NewWithParenthesesFixer"))
            .count(),
        1
    );
    assert_eq!(
        names
            .iter()
            .filter(|n| n.ends_with(r"\NoTrailingCommaInSinglelineFixer"))
            .count(),
        2
    );
}

#[test]
fn rules_that_undo_each_other_are_refused() {
    let json = r#"{"rules": [
        {"class": "PhpCsFixer\\Fixer\\ControlStructure\\YodaStyleFixer", "config": {}},
        {"class": "SlevomatCodingStandard\\Sniffs\\ControlStructures\\DisallowYodaComparisonSniff", "config": {}}
    ]}"#;
    assert!(
        read(json)
            .err()
            .unwrap()
            .contains("mutually exclude each other")
    );
    let skipped = json.replace(
        "]}",
        r#"], "skips": [{"class": "PhpCsFixer\\Fixer\\ControlStructure\\YodaStyleFixer"}]}"#,
    );
    assert!(read(&skipped).is_ok());
}

#[test]
fn a_rule_skipped_on_paths_does_nothing_there() {
    let json = format!(
        r#"{{"rules": [{{"class": "{ARRAY_SYNTAX}", "config": {{}}}}],
            "skips": [{{"class": "{ARRAY_SYNTAX}", "paths": ["*/legacy/*"]}}]}}"#
    );
    let config = read(&json).unwrap();
    let fixer = &config.fixers[0];
    let fix = |path: &str| {
        let mut s = Stream::from_source(b"<?php $a = array(1);");
        s.path = Some(path.into());
        fixer.fix(&mut s)
    };
    assert!(!fix("/app/legacy/a.php"));
    assert!(fix("/app/src/a.php"));
}

#[test]
fn a_skipped_code_of_a_sniff_is_not_reported() {
    let camel_caps = r"PHP_CodeSniffer\\Standards\\PSR1\\Sniffs\\Methods\\CamelCapsMethodNameSniff";
    let errors = |skip: &str, path: &str| {
        let json = format!(
            r#"{{"rules": [{{"class": "{camel_caps}", "config": {{}}}}],
                "skips": [{{"class": "{camel_caps}.{skip}}}]}}"#
        );
        let config = read(&json).unwrap();
        assert!(config.ignored_options.is_empty());
        let code = b"<?php class Foo { public function foo_bar() {} }";
        find_errors(&config.fixers, code, Path::new(path)).len()
    };
    assert_eq!(errors(r#"NotCamelCaps""#, "/app/src/a.php"), 0);
    assert_eq!(errors(r#"Other""#, "/app/src/a.php"), 1);
    let on_src = r#"NotCamelCaps", "paths": ["*/src/*"]"#;
    assert_eq!(errors(on_src, "/app/src/a.php"), 0);
    assert_eq!(errors(on_src, "/app/lib/a.php"), 1);
}

#[test]
fn a_skipped_code_of_a_sniff_that_fixes_needs_the_php_engine() {
    let json = r#"{"rules": [{
        "class": "PHP_CodeSniffer\\Standards\\Squiz\\Sniffs\\WhiteSpace\\SuperfluousWhitespaceSniff",
        "config": {}
    }], "skips": [{
        "class": "PHP_CodeSniffer\\Standards\\Squiz\\Sniffs\\WhiteSpace\\SuperfluousWhitespaceSniff.EmptyLines"
    }]}"#;
    assert_eq!(
        read(json).unwrap().ignored_options,
        [
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff: withSkip(.EmptyLines)"
        ]
    );
}

#[test]
fn reads_extensions_and_defaults_to_php() {
    let extensions = |json: &str| read(json).unwrap().extensions;
    assert_eq!(extensions(r#"{"rules": []}"#), ["php"]);
    assert_eq!(
        extensions(r#"{"extensions": ["php", "phtml"], "rules": []}"#),
        ["php", "phtml"]
    );
}

#[test]
fn four_spaces_two_spaces_or_a_tab_indent() {
    let indent = |json: &str| read(json).map(|config| config.indent);
    assert_eq!(indent(r#"{"rules": []}"#), Ok("    "));
    assert_eq!(indent(r#"{"indent": "", "rules": []}"#), Ok("    "));
    assert_eq!(indent(r#"{"indent": "    ", "rules": []}"#), Ok("    "));
    assert_eq!(indent(r#"{"indent": "  ", "rules": []}"#), Ok("  "));
    assert_eq!(indent(r#"{"indent": "\t", "rules": []}"#), Ok("\t"));
    assert_eq!(
        indent(r#"{"indent": "   ", "rules": []}"#),
        Err(r#"unsupported indent "   "; use four spaces, two spaces or a tab"#.to_string())
    );
}

#[test]
fn rules_of_one_priority_run_in_the_order_ecs_lists_them() {
    let linebreak = r"PhpCsFixer\\Fixer\\Operator\\OperatorLinebreakFixer";
    let chaining = r"PhpCsFixer\\Fixer\\Whitespace\\MethodChainingIndentationFixer";
    let list = r"Symplify\\CodingStandard\\Fixer\\ArrayNotation\\ArrayListItemNewlineFixer";
    let json = format!(
        r#"{{"rules": [{{"class": "{linebreak}"}}, {{"class": "{chaining}"}}, {{"class": "{list}"}}]}}"#
    );
    assert_eq!(
        names(&json),
        [
            list.replace(r"\\", r"\"),
            linebreak.replace(r"\\", r"\"),
            chaining.replace(r"\\", r"\"),
        ]
    );
}
