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
