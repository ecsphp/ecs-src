//! The fixes of PHP-CS-Fixer 3.95.28 - 3.95.33, with the output PHP-CS-Fixer
//! 3.95.33 gives for each.

use ecs_rust::json::Value;
use ecs_rust::rules;
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(rule: &str, options: &str, src: &str, want: &str) {
    let mut f = rules::all()
        .into_iter()
        .find(|f| f.name() == rule)
        .expect("is a rule");
    if !options.is_empty() {
        f = f
            .with_config(&Value::parse(options).unwrap())
            .expect("takes options");
    }
    for (src, want) in [(src, want), (want, want)] {
        let mut s = Stream::from_source(src.as_bytes());
        let changed = f.is_candidate(&s) && f.fix(&mut s);
        s.clear_empty_tokens();
        assert_eq!(String::from_utf8(s.render()).unwrap(), want, "{src}");
        assert_eq!(changed, src != want, "{src}");
    }
}

#[test]
fn switch_continue_to_break_parentheses_in_loop_condition() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SwitchContinueToBreakFixer";
    // nested for with parentheses in condition
    assert_fixes(
        rule,
        "",
        r##"<?php
switch ($a) {
    case 1:
        for ($i = 1; ($n + 1) > $i; ++$i) {
            if ($b) {
                continue;
            }
        }

        continue;
}
"##,
        r##"<?php
switch ($a) {
    case 1:
        for ($i = 1; ($n + 1) > $i; ++$i) {
            if ($b) {
                continue;
            }
        }

        break;
}
"##,
    );
}

#[test]
fn use_arrow_functions_pipe_operand() {
    let rule = r"PhpCsFixer\Fixer\FunctionNotation\UseArrowFunctionsFixer";
    // do not convert closure on the right-hand side of pipe operator
    let src = r##"<?php
$result = 5
    |> function ($v) { return $v + 1; }
    |> strval(...);
"##;
    assert_fixes(rule, "", src, src);
    // do not convert static closure on the right-hand side of pipe operator
    let src = r##"<?php
$result = $value |> static function (int $v): int { return $v * 2; };
"##;
    assert_fixes(rule, "", src, src);
    // do not convert closure with attribute on the right-hand side of pipe operator
    let src = r##"<?php
$result = $value |> #[Pure] static function (int $v): int { return $v * 2; };
"##;
    assert_fixes(rule, "", src, src);
    // do not convert closure on the left-hand side of pipe operator
    let src = r##"<?php
$double = static function (int $v): int { return $v * 2; } |> memoize(...);
"##;
    assert_fixes(rule, "", src, src);
    // convert parenthesized closure in pipe chain
    assert_fixes(
        rule,
        "",
        r##"<?php
$result = 5 |> (function ($v) { return $v + 1; }) |> strval(...);
"##,
        r##"<?php
$result = 5 |> (fn ($v) => $v + 1) |> strval(...);
"##,
    );
    // convert closure used as argument in pipe chain
    assert_fixes(
        rule,
        "",
        r##"<?php
$result = 5 |> wrap(function ($v) { return $v + 1; }) |> strval(...);
"##,
        r##"<?php
$result = 5 |> wrap(fn ($v) => $v + 1) |> strval(...);
"##,
    );
}

#[test]
fn new_with_parentheses_before_operators() {
    let rule = r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer";
    // concat
    assert_fixes(
        rule,
        "",
        r##"<?php $a = new X . "foo";"##,
        r##"<?php $a = new X() . "foo";"##,
    );
    // coalesce
    assert_fixes(
        rule,
        "",
        r##"<?php $a = new X ?? $b;"##,
        r##"<?php $a = new X() ?? $b;"##,
    );
    // match arm
    assert_fixes(
        rule,
        "",
        r##"<?php $a = match ($b) { 1 => new X, default => new Y };"##,
        r##"<?php $a = match ($b) { 1 => new X(), default => new Y() };"##,
    );
    // concat, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = new X() . "foo";"##,
        r##"<?php $a = new X . "foo";"##,
    );
    // coalesce, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = new X() ?? $b;"##,
        r##"<?php $a = new X ?? $b;"##,
    );
    // match arm, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = match ($b) { 1 => new X(), default => new Y() };"##,
        r##"<?php $a = match ($b) { 1 => new X, default => new Y };"##,
    );
    // whitespace stays, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = new X () . "a";"##,
        r##"<?php $a = new X  . "a";"##,
    );
    // comment stays, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = new X/* c */() . "a";"##,
        r##"<?php $a = new X/* c */ . "a";"##,
    );
    // dynamic class, named_class off
    assert_fixes(
        rule,
        r##"{"named_class": false}"##,
        r##"<?php $a = new $b->c() . new self::$m[0]();"##,
        r##"<?php $a = new $b->c . new self::$m[0];"##,
    );
    // method call keeps parentheses, named_class off
    let src = r##"<?php $a = new X()->foo() . new Y()?->bar;"##;
    assert_fixes(rule, r##"{"named_class": false}"##, src, src);
    // arguments keep parentheses, named_class off
    let src = r##"<?php $a = new X(1) . new Y;"##;
    assert_fixes(rule, r##"{"named_class": false}"##, src, src);
}

#[test]
fn single_space_around_construct_clone_before_parenthesis() {
    let rule = r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer";
    // clone(
    let src = r##"<?php clone($foo);"##;
    assert_fixes(
        rule,
        r##"{"constructs_followed_by_a_single_space": ["clone"]}"##,
        src,
        src,
    );
    // clone   (
    assert_fixes(
        rule,
        r##"{"constructs_followed_by_a_single_space": ["clone"]}"##,
        r##"<?php clone   ($foo);"##,
        r##"<?php clone ($foo);"##,
    );
    // clone with
    let src = r##"<?php $copy = clone($object, ["name" => "new"]);"##;
    assert_fixes(
        rule,
        r##"{"constructs_followed_by_a_single_space": ["clone"]}"##,
        src,
        src,
    );
}

#[test]
fn statement_indentation_after_open_tag_in_block() {
    let rule = r"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer";
    // comment right after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php
// c
$t = 1;
?>
<div></div>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php
    // c
    $t = 1;
    ?>
<div></div>
<?php } ?>
"##,
    );
    // statement right after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php
$t = 1;
$u = 2;
?>
<div></div>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php
    $t = 1;
    $u = 2;
    ?>
<div></div>
<?php } ?>
"##,
    );
    // doc comment right after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php
/** c */
$t = 1;
?>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php
    /** c */
    $t = 1;
    ?>
<?php } ?>
"##,
    );
    // multiline comment right after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php
/*
 * c
 */
$t = 1;
?>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php
    /*
 * c
 */
    $t = 1;
    ?>
<?php } ?>
"##,
    );
    // blank line after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php

// c
$t = 1;
?>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php

    // c
    $t = 1;
    ?>
<?php } ?>
"##,
    );
    // control structure right after open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { ?>
<?php
foreach ($a as $b) {
echo 2;
}
?>
<?php } ?>
"##,
        r##"<?php if ($a) { ?>
<?php
foreach ($a as $b) {
    echo 2;
}
    ?>
<?php } ?>
"##,
    );
    // comment right after open tag inside alternative syntax
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) : ?>
<?php
// c
$t = 1;
?>
<div></div>
<?php endif; ?>
"##,
        r##"<?php if ($a) : ?>
<?php
    // c
    $t = 1;
    ?>
<div></div>
<?php endif; ?>
"##,
    );
    // html before open tag inside block
    assert_fixes(
        rule,
        "",
        r##"<?php foreach ($a as $b) { ?>
  <?php
  // c
  $t = 1;
  ?>
<?php } ?>
"##,
        r##"<?php foreach ($a as $b) { ?>
  <?php
  // c
  $t = 1;
    ?>
<?php } ?>
"##,
    );
}

#[test]
fn simplified_if_return_after_elseif_chain() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SimplifiedIfReturnFixer";
    // else-if after a branch that does not return
    let src = r##"<?php if ($bar) { $baz = 1; } else if ($foo) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
    // else-if-braceless after a branch that does not return
    let src = r##"<?php if ($bar) $baz = 1; else if ($foo) return false; return true;"##;
    assert_fixes(rule, "", src, src);
    // elseif after a branch that does not return
    let src = r##"<?php if ($bar) { $baz = 1; } elseif ($foo) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
    // elseif-braceless after a branch that does not return
    let src = r##"<?php if ($bar) $baz = 1; elseif ($foo) return false; return true;"##;
    assert_fixes(rule, "", src, src);
    // elseif after an elseif that does not return
    let src = r##"<?php if ($bar) { return $bar; } elseif ($baz) { $baz = 1; } elseif ($foo) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
    // elseif after branches that end with throw and return
    assert_fixes(
        rule,
        "",
        r##"<?php if ($bar) { throw new Exception(); } elseif ($baz) { return $baz; } elseif ($foo) { return true; } return false;"##,
        r##"<?php if ($bar) { throw new Exception(); } elseif ($baz) { return $baz; } return (bool) ($foo);"##,
    );
    // elseif after a branch that ends with exit
    assert_fixes(
        rule,
        "",
        r##"<?php if ($a) { exit; } elseif ($foo) { return true; } return false;"##,
        r##"<?php if ($a) { exit; } return (bool) ($foo);"##,
    );
    // elseif after a braceless throw
    let src = r##"<?php if ($a) return 1; elseif ($b) throw new X(); elseif ($foo) return true; return false;"##;
    assert_fixes(rule, "", src, src);
    // elseif after a branch with a nested return
    let src =
        r##"<?php if ($a) { if ($b) { return 1; } } elseif ($foo) { return true; } return false;"##;
    assert_fixes(rule, "", src, src);
}

#[test]
fn numeric_literal_separator_exponent() {
    let rule = r"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer";
    // 01234567e10
    assert_fixes(
        rule,
        "",
        r##"<?php echo 01234567e10;"##,
        r##"<?php echo 01_234_567e10;"##,
    );
    // 0123E5
    assert_fixes(
        rule,
        "",
        r##"<?php echo 0123E5;"##,
        r##"<?php echo 0_123E5;"##,
    );
    // 01e-12345
    assert_fixes(
        rule,
        "",
        r##"<?php echo 01e-12345;"##,
        r##"<?php echo 01e-12_345;"##,
    );
    // 1.5E+3
    let src = r##"<?php echo 1.5E+3;"##;
    assert_fixes(rule, "", src, src);
    // .5e+5
    let src = r##"<?php echo .5e+5;"##;
    assert_fixes(rule, "", src, src);
    // 1e+12345
    assert_fixes(
        rule,
        "",
        r##"<?php echo 1e+12345;"##,
        r##"<?php echo 1e+12_345;"##,
    );
    // 1e+123456
    assert_fixes(
        rule,
        "",
        r##"<?php echo 1e+123456;"##,
        r##"<?php echo 1e+123_456;"##,
    );
    // 1234.5678e+1234
    assert_fixes(
        rule,
        "",
        r##"<?php echo 1234.5678e+1234;"##,
        r##"<?php echo 1_234.567_8e+1_234;"##,
    );
}

#[test]
fn switch_case_space_with_fine_default() {
    let rule = r"PhpCsFixer\Fixer\ControlStructure\SwitchCaseSpaceFixer";
    // default case is fine
    assert_fixes(
        rule,
        "",
        r##"<?php
                switch ($a) {
                    case "prod" :
                    case "stg"   :
                    case "dev":
                    case "test"    :
                    default:
                }
"##,
        r##"<?php
                switch ($a) {
                    case "prod":
                    case "stg":
                    case "dev":
                    case "test":
                    default:
                }
"##,
    );
}

#[test]
fn single_import_per_statement_anonymous_class_with_closure_argument() {
    let rule = r"PhpCsFixer\Fixer\Import\SingleImportPerStatementFixer";
    // closure argument
    let src = r##"<?php $foo = new class(function () use ($a, $b): void {}) {};"##;
    assert_fixes(rule, "", src, src);
    // trait use
    let src = r##"<?php

$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
};
"##;
    assert_fixes(rule, "", src, src);
    // trait use and imports
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\B, A\C;
$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
        r##"<?php
use A\B;
use A\C;
$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
    );
}

#[test]
fn no_unused_imports_anonymous_class_with_closure_argument() {
    let rule = r"PhpCsFixer\Fixer\Import\NoUnusedImportsFixer";
    // trait use
    let src = r##"<?php

$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
};
"##;
    assert_fixes(rule, "", src, src);
    // trait use and imports
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\B, A\C;
$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
        r##"<?php
$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
    );
}

#[test]
fn single_line_after_imports_anonymous_class_with_closure_argument() {
    let rule = r"PhpCsFixer\Fixer\Import\SingleLineAfterImportsFixer";
    // trait use
    let src = r##"<?php

$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
};
"##;
    assert_fixes(rule, "", src, src);
    // trait use and imports
    assert_fixes(
        rule,
        "",
        r##"<?php
use A\B, A\C;
$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
        r##"<?php
use A\B, A\C;

$foo = new class(function () use ($a, $b): void {}) {
    use Bar, Baz;
    public function x() { return function () use ($c, $d) {}; }
};
"##,
    );
}

#[test]
fn fully_qualified_strict_types_see_function_and_reserved_name() {
    let rule = r"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer";
    // ignore @see with function reference
    let src = r##"<?php

use Foo\Bar;

/**
 * @see bar()
 * {@see bar()}
 * @see \Foo\Bar()
 */
function baz(Bar $bar): void {}"##;
    assert_fixes(rule, "", src, src);
    // @see with class and method reference
    assert_fixes(
        rule,
        "",
        r##"<?php

use Foo\Bar;

/**
 * @see \Foo\Bar
 * @see \Foo\Bar::baz()
 */
function baz(Bar $bar): void {}
"##,
        r##"<?php

use Foo\Bar;

/**
 * @see Bar
 * @see Bar::baz()
 */
function baz(Bar $bar): void {}
"##,
    );
    // do not import if short name is reserved type
    assert_fixes(
        rule,
        r##"{"import_symbols": true}"##,
        r##"<?php

namespace Ns;

class Resource
{
    public \Ns2\Resource $resource;
    public \Ns2\City $city;
}
"##,
        r##"<?php

namespace Ns;
use Ns2\City;

class Resource
{
    public \Ns2\Resource $resource;
    public City $city;
}
"##,
    );
    // do not import reserved short names
    assert_fixes(
        rule,
        r##"{"import_symbols": true}"##,
        r##"<?php

namespace Ns;

function f(\Ns2\String $a, \Ns2\Mixed $b, \Ns2\Sub\Int $c, \Ns2\Sub\Foo $d): \Ns2\Void {}
"##,
        r##"<?php

namespace Ns;
use Ns2\Sub\Foo;

function f(\Ns2\String $a, \Ns2\Mixed $b, \Ns2\Sub\Int $c, Foo $d): \Ns2\Void {}
"##,
    );
}
