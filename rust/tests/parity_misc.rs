//! Parity with PHP ECS: the expected code comes from PHP ECS.

use std::fs;

use ecs_rust::ecs_config::read;
use ecs_rust::lint::resolve_php_binary;
use ecs_rust::runner::{RunOptions, run};
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, code: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

#[test]
fn phpdoc_no_duplicate_types_callable_return() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoDuplicateTypesFixer"#,
            r#"{}"#,
            r#"<?php

/**
 * @param  A|int|\Closure(int, \Throwable): A|int  $a
 */
function f($a) {}
"#,
        ),
        r#"<?php

/**
 * @param  A|int|\Closure(int, \Throwable): A  $a
 */
function f($a) {}
"#
    );
}

#[test]
fn standalone_line_in_multiline_array_like_tokens_newliner() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer"#,
            r#"{}"#,
            r#"<?php

return [

    /* c */
    'a' => 1, /* d */ 'b' => 2,

];
"#,
        ),
        r#"<?php

return [
    /* c */
    'a' => 1, /* d */ 'b' => 2,
];
"#
    );
}

#[test]
fn class_attributes_separation_misread_anonymous_class_and_trailing_comment() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer"#,
            r#"{"elements": {"const": "one", "property": "one", "method": "one"}}"#,
            r#"<?php

$x = new class([new class() {
    public $a;
}]) extends B {
    public $b;
};

class C
{
    const A = 1; // a
    const B = 2;
}
"#,
        ),
        r#"<?php

$x = new class([new class() {
    public $a;
}]) extends B {

    public $b;
};

class C
{
    const A = 1; // a

    const B = 2;
}
"#
    );
}

#[test]
fn standardize_increment_static_property() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\StandardizeIncrementFixer"#,
            r#"{}"#,
            r#"<?php

static::$a += 1;
Foo::$b -= 1;
$c = parent::$d += 1;
"#,
        ),
        r#"<?php

++static::$a;
--Foo::$b;
$c = ++parent::$d;
"#
    );
}

#[test]
fn method_chaining_indentation_drops_blank_lines() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\MethodChainingIndentationFixer"#,
            r#"{}"#,
            r#"<?php

$node
    ->a()
        ->b()

        ->c()

        // d
        ->e();
"#,
        ),
        r#"<?php

$node
    ->a()
    ->b()
    ->c()

        // d
    ->e();
"#
    );
}

#[test]
fn yoda_style_class_constant_of_property() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"equal": false, "identical": false, "less_and_greater": false}"#,
            r#"<?php

if ($a->b::class === $c) {}
if ($a->b::C === $c) {}
"#,
        ),
        r#"<?php

if ($c === $a->b::class) {}
if ($a->b::C === $c) {}
"#
    );
}

#[test]
fn no_trailing_whitespace_in_comment_before_close_tag() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\NoTrailingWhitespaceInCommentFixer"#,
            r#"{}"#,
            r#"<p><?php if ($a) { // b ?></p><?php } ?>
"#,
        ),
        r#"<p><?php if ($a) { // b?></p><?php } ?>
"#
    );
}

#[test]
fn method_argument_space_grouping_parentheses() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\MethodArgumentSpaceFixer"#,
            r#"{}"#,
            r#"<?php

$a = $b.(1 === $c
    ? 2 : 3
);
if ($d && ($e
    || $f)
) {}
"#,
        ),
        r#"<?php

$a = $b.(
    1 === $c
    ? 2 : 3
);
if ($d && ($e
    || $f)
) {}
"#
    );
}

#[test]
fn class_reference_name_casing_skips_interfaces() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer"#,
            r#"{}"#,
            r#"<?php

$a = \DateTimeinterface::ATOM;
$b = new \datetime();
"#,
        ),
        r#"<?php

$a = \DateTimeinterface::ATOM;
$b = new \DateTime();
"#
    );
}

#[test]
fn array_list_item_newline_no_comma_after_heredoc() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer"#,
            r#"{}"#,
            r#"<?php

$a = ['b' => <<<X
    c
    X];
"#,
        ),
        r#"<?php

$a = ['b' => <<<X
    c
    X];
"#
    );
}

#[test]
fn php_unit_method_casing_renames_called_test() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"#,
            r#"{}"#,
            r#"<?php

class FooTest extends TestCase
{
    public function test_a(): void
    {
        $this->test_a();
    }
}
"#,
        ),
        r#"<?php

class FooTest extends TestCase
{
    public function testA(): void
    {
        $this->test_a();
    }
}
"#
    );
}

#[test]
fn errors_have_the_lines_of_the_file_on_the_disk() {
    let dir = std::env::temp_dir().join(format!("ecs-rust-lines-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.php");
    fs::write(
        &path,
        "<?php\n/**\n * A.\n */\n\n\nfunction a() {}\n// TODO b\n",
    )
    .unwrap();
    let json = r#"{"rules": [
        {"class": "PHP_CodeSniffer\\Standards\\PEAR\\Sniffs\\Commenting\\FunctionCommentSniff", "config": {}},
        {"class": "PHP_CodeSniffer\\Standards\\Generic\\Sniffs\\Commenting\\TodoSniff", "config": {}}
    ]}"#;
    let config = read(json).unwrap();
    let files = std::slice::from_ref(&path);
    let error_lines = |write: bool| -> Vec<usize> {
        let options = RunOptions {
            write,
            diffs: false,
            indent: "    ",
            php: None,
        };
        let results = run(&config.fixers, files, &options, &|| {}).unwrap();
        results[0].errors.iter().map(|e| e.line).collect()
    };
    assert_eq!(error_lines(false), [8]);
    // the fix removes two blank lines above
    assert_eq!(error_lines(true), [6]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn unparseable_file_is_left_unchanged() {
    let Some(php) = resolve_php_binary() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("ecs-rust-unparseable-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bad.php");
    let code = "<?php\n\n); // bad syntax\n\n";
    fs::write(&path, code).unwrap();
    let json = r#"{"rules": [{"class": "PhpCsFixer\\Fixer\\Whitespace\\SingleBlankLineAtEofFixer", "config": {}}]}"#;
    let config = read(json).unwrap();
    let options = RunOptions {
        write: true,
        diffs: false,
        indent: "    ",
        php: Some(&php),
    };
    let results = run(
        &config.fixers,
        std::slice::from_ref(&path),
        &options,
        &|| {},
    )
    .unwrap();
    assert!(results[0].applied_rules.is_empty());
    assert!(results[0].errors.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), code);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn constant_spacing_removes_comment_lines_between_line_ends() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{}"#,
            "<?php\n\nclass A\n{\n    public const A = 1;  \n// a\n\n    public const B = 2;\n}\n",
        ),
        "<?php\n\nclass A\n{\n    public const A = 1;  \n\n    public const B = 2;\n}\n"
    );
}

#[test]
fn compile_error_file_is_fixed() {
    let Some(php) = resolve_php_binary() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("ecs-rust-compile-error-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("closure.php");
    // a closure in an attribute fails to compile before PHP 8.5, but parses
    fs::write(
        &path,
        "<?php\n\n#[A(static function () {})]\nclass B {}\n\n\n",
    )
    .unwrap();
    let json = r#"{"rules": [{"class": "PhpCsFixer\\Fixer\\Whitespace\\SingleBlankLineAtEofFixer", "config": {}}]}"#;
    let config = read(json).unwrap();
    let options = RunOptions {
        write: true,
        diffs: false,
        indent: "    ",
        php: Some(&php),
    };
    run(
        &config.fixers,
        std::slice::from_ref(&path),
        &options,
        &|| {},
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "<?php\n\n#[A(static function () {})]\nclass B {}\n"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn array_opener_and_closer_newline_breaks_after_heredoc() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer"#,
            r#"{}"#,
            r#"<?php

$a = ['b' => <<<X
    c
    X];
"#,
        ),
        r#"<?php

$a = [
'b' => <<<X
    c
    X
];
"#
    );
}

#[test]
fn class_attributes_separation_one_token_element() {
    // the stray ";" is an element of one token; the output is blink's
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer"#,
            r#"{}"#,
            "<?php\n\nclass A\n{\n    private $a;;\n    public $b;\n}\n",
        ),
        "<?php\n\nclass A\n{\n    private $a;;\n\n    public $b;\n}\n"
    );
}

#[test]
fn array_list_item_newline_parentheses_in_string() {
    // PHP gives the "(" and ")" of the string their own tokens, so they pair
    let code = r#"<?php

$a = [
    'accessor' => static function (string $accessor) use ($propertyMetadata, $className, $name): string {
        $accessor = "$functionName($arguments)";
    },
];
"#;
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer"#,
            r#"{}"#,
            code,
        ),
        code
    );
}

#[test]
fn array_list_item_newline_braces_in_string() {
    // the "{" and "}" around code in a string are tokens of their own in PHP
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer"#,
            r#"{}"#,
            r#"<?php

$a = [
    [
        'id' => "0-{$segmentA->getId()}", 'name' => $segmentA->getName(), 'link' => "/s/segments/view/{$segmentA->getId()}",
    ],
];
"#,
        ),
        r#"<?php

$a = [
    [
        'id' => "0-{$segmentA->getId()}",
'name' => $segmentA->getName(),
'link' => "/s/segments/view/{$segmentA->getId()}",
    ],
];
"#
    );
}
