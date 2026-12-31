//! Deprecated PHP-CS-Fixer names run as their successor, configured the way the
//! deprecated fixer configures it. The expected outputs are blink's.

use ecs_rust::config::fixers;
use ecs_rust::fixer::apply;
use ecs_rust::stream::Stream;

fn fix(name: &str, src: &str) -> String {
    let json = format!(r#"{{"rules": ["{}"]}}"#, name.replace('\\', "\\\\"));
    let mut s = Stream::from_source(src.as_bytes());
    apply(&fixers(&json).unwrap(), &mut s);
    String::from_utf8(s.render()).unwrap()
}

const COMMAS: &str = "<?php
$a = [1, 2, ];
[$b, $c, ] = $d;
list($e, ) = $f;
foo(1, 2, );
$g = array(1, );
";

#[test]
fn no_trailing_comma_in_singleline_array() {
    let want = "<?php
$a = [1, 2];
[$b, $c, ] = $d;
list($e, ) = $f;
foo(1, 2, );
$g = array(1);
";
    let name = r"PhpCsFixer\Fixer\ArrayNotation\NoTrailingCommaInSinglelineArrayFixer";
    assert_eq!(fix(name, COMMAS), want);
}

#[test]
fn no_trailing_comma_in_list_call() {
    let want = "<?php
$a = [1, 2, ];
[$b, $c] = $d;
list($e) = $f;
foo(1, 2, );
$g = array(1, );
";
    let name = r"PhpCsFixer\Fixer\ControlStructure\NoTrailingCommaInListCallFixer";
    assert_eq!(fix(name, COMMAS), want);
}

#[test]
fn no_trailing_comma_in_singleline_function_call() {
    let want = "<?php
$a = [1, 2, ];
[$b, $c] = $d;
list($e) = $f;
foo(1, 2);
$g = array(1, );
";
    let name = r"PhpCsFixer\Fixer\FunctionNotation\NoTrailingCommaInSinglelineFunctionCallFixer";
    assert_eq!(fix(name, COMMAS), want);
}

#[test]
fn function_typehint_space() {
    let src = "<?php\nfunction a(int  $a, string$b) {}\nclass A { private int  $c; }\n";
    let want = "<?php\nfunction a(int $a, string $b) {}\nclass A { private int  $c; }\n";
    let name = r"PhpCsFixer\Fixer\FunctionNotation\FunctionTypehintSpaceFixer";
    assert_eq!(fix(name, src), want);
}

#[test]
fn single_space_after_construct() {
    let src = "<?php
function a():  int { return  1; }
$a = new  B;
foreach ($a  as  $b) {}
class C { public(set)  string $d; }
";
    let want = "<?php
function a():  int { return 1; }
$a = new B;
foreach ($a  as $b) {}
class C { public(set)  string $d; }
";
    let name = r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAfterConstructFixer";
    assert_eq!(fix(name, src), want);
}

#[test]
fn escape_implicit_backslashes() {
    let src = "<?php\n$a = 'a\\\\d';\n$b = \"a\\d\";\n";
    let want = "<?php\n$a = 'a\\\\d';\n$b = \"a\\\\d\";\n";
    let name = r"PhpCsFixer\Fixer\StringNotation\EscapeImplicitBackslashesFixer";
    assert_eq!(fix(name, src), want);
}

fn fix_with_options(name: &str, options: &str, src: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": "{}", "config": {options}}}]}}"#,
        name.replace('\\', "\\\\")
    );
    let config = ecs_rust::ecs_config::read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    let mut s = Stream::from_source(src.as_bytes());
    apply(&config.fixers, &mut s);
    String::from_utf8(s.render()).unwrap()
}

#[test]
fn single_space_after_construct_with_constructs() {
    let src = "<?php
use  function  B\\e;
function a():  int { return  1; }
$a = new  B;
echo  1;
foreach ($a  as  $b) {}
class C { use  T; public(set)  string $d; }
$f = function ()  use  ($a) {};
yield   from  [1];
";
    let name = r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAfterConstructFixer";
    let want = "<?php
use  function  B\\e;
function a(): int { return  1; }
$a = new B;
echo 1;
foreach ($a  as  $b) {}
class C { use  T; public(set)  string $d; }
$f = function ()  use  ($a) {};
yield from  [1];
";
    let options = r#"{"constructs": ["new", "echo", "type_colon"]}"#;
    assert_eq!(fix_with_options(name, options, src), want);

    let want = "<?php
use function B\\e;
function a():  int { return  1; }
$a = new  B;
echo  1;
foreach ($a  as $b) {}
class C { use T; public(set)  string $d; }
$f = function ()  use ($a) {};
yield from [1];
";
    let options = r#"{"constructs": ["yield_from", "as", "use_lambda", "use_trait", "function_import", "use"]}"#;
    assert_eq!(fix_with_options(name, options, src), want);

    let want = src.replace("yield   from", "yield from");
    assert_eq!(fix_with_options(name, r#"{"constructs": []}"#, src), want);
}

#[test]
fn escape_implicit_backslashes_with_options() {
    let src = "<?php\n$a = 'a\\d';\n$b = \"a\\d\";\n$c = <<<EOT\na\\d\nEOT;\n";
    let name = r"PhpCsFixer\Fixer\StringNotation\EscapeImplicitBackslashesFixer";
    let want = "<?php\n$a = 'a\\\\d';\n$b = \"a\\\\d\";\n$c = <<<EOT\na\\\\d\nEOT;\n";
    let options = r#"{"single_quoted": true}"#;
    assert_eq!(fix_with_options(name, options, src), want);

    let want = "<?php\n$a = 'a\\d';\n$b = \"a\\d\";\n$c = <<<EOT\na\\\\d\nEOT;\n";
    let options = r#"{"double_quoted": false}"#;
    assert_eq!(fix_with_options(name, options, src), want);

    let options = r#"{"double_quoted": false, "heredoc_syntax": false}"#;
    assert_eq!(fix_with_options(name, options, src), src);
}

#[test]
fn options_of_a_deprecated_name_with_its_own_are_not_reported() {
    let name = r"PhpCsFixer\Fixer\ArrayNotation\NoTrailingCommaInSinglelineArrayFixer";
    let options = r#"{"elements": ["arguments"]}"#;
    let want = "<?php\n$a = [1, 2];\nfoo(1, 2, );\n";
    assert_eq!(
        fix_with_options(name, options, "<?php\n$a = [1, 2, ];\nfoo(1, 2, );\n"),
        want
    );
}

#[test]
fn deprecated_names_are_listed_sorted() {
    let names = ecs_rust::config::deprecated_names();
    assert_eq!(names.len(), 11);
    assert!(names.is_sorted());
    assert_eq!(
        names[0],
        r"PhpCsFixer\Fixer\ArrayNotation\NoTrailingCommaInSinglelineArrayFixer"
    );
}

#[test]
fn no_unneeded_curly_braces_with_namespaces() {
    let src = "<?php\nnamespace Foo {\n    echo 1;\n}";
    let name = r"PhpCsFixer\Fixer\ControlStructure\NoUnneededCurlyBracesFixer";
    assert_eq!(fix_with_options(name, "{}", src), src);
    let want = "<?php\nnamespace Foo;\n    echo 1;\n";
    assert_eq!(fix_with_options(name, r#"{"namespaces": true}"#, src), want);
}

#[test]
fn the_successors_take_their_own_options() {
    let src = "<?php\nif ($a) {\n}  else  {\n}\nforeach ($a  as  $b) {}\nyield   from  [1];\n";
    let name = r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer";
    let options = r#"{
        "constructs_contain_a_single_space": [],
        "constructs_preceded_by_a_single_space": ["else"],
        "constructs_followed_by_a_single_space": ["as"]
    }"#;
    let want = "<?php\nif ($a) {\n} else  {\n}\nforeach ($a  as $b) {}\nyield   from  [1];\n";
    assert_eq!(fix_with_options(name, options, src), want);

    let src = "<?php\n$a = 'a\\d';\n$b = \"a\\\\d\";\n$c = <<<EOT\na\\d\nEOT;\n";
    let name = r"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer";
    let options =
        r#"{"single_quoted": "escape", "double_quoted": "unescape", "heredoc": "ignore"}"#;
    let want = "<?php\n$a = 'a\\\\d';\n$b = \"a\\d\";\n$c = <<<EOT\na\\d\nEOT;\n";
    assert_eq!(fix_with_options(name, options, src), want);
}

#[test]
fn names_that_take_options() {
    let names = ecs_rust::config::configurable_names();
    for name in [
        r"PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer",
        // configured the way the deprecated fixer is, or as its successor
        r"PhpCsFixer\Fixer\StringNotation\EscapeImplicitBackslashesFixer",
        r"PhpCsFixer\Fixer\Operator\NewWithBracesFixer",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    let without = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff";
    assert!(!names.contains(&without));
}
