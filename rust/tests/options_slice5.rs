//! Rule options; the expected code comes from blink.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, code: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

const NON_CAPTURING_CATCH_INPUT: &str = r#"<?php
try {
    foo();
} catch (A $e) {
    bar();
} catch (B | C $e2) {
    log($e2);
}
"#;

#[test]
fn non_capturing_catch_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\RequireNonCapturingCatchSniff"#,
            r#"{"enable": true}"#,
            NON_CAPTURING_CATCH_INPUT,
        ),
        r#"<?php
try {
    foo();
} catch (A) {
    bar();
} catch (B | C $e2) {
    log($e2);
}
"#
    );
}

#[test]
fn non_capturing_catch_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\RequireNonCapturingCatchSniff"#,
            r#"{"enable": false}"#,
            NON_CAPTURING_CATCH_INPUT,
        ),
        NON_CAPTURING_CATCH_INPUT
    );
}

const DISALLOW_COMMA_CALL_ALL_INPUT: &str = r#"<?php
foo($a, $b,);
foo(
    $a,
    $b,
);
foo(
    $a,
    $b
);
new Foo(1,
    2, );
$x->bar(1, );
"#;

#[test]
fn disallow_comma_call_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInCallSniff"#,
            r#"{"onlySingleLine": false}"#,
            DISALLOW_COMMA_CALL_ALL_INPUT,
        ),
        r#"<?php
foo($a, $b);
foo(
    $a,
    $b
);
foo(
    $a,
    $b
);
new Foo(1,
    2);
$x->bar(1);
"#
    );
}

#[test]
fn disallow_comma_call_single_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInCallSniff"#,
            r#"{"onlySingleLine": true}"#,
            DISALLOW_COMMA_CALL_ALL_INPUT,
        ),
        r#"<?php
foo($a, $b);
foo(
    $a,
    $b,
);
foo(
    $a,
    $b
);
new Foo(1,
    2, );
$x->bar(1);
"#
    );
}

#[test]
fn require_comma_call_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInCallSniff"#,
            r#"{"enable": true}"#,
            DISALLOW_COMMA_CALL_ALL_INPUT,
        ),
        r#"<?php
foo($a, $b,);
foo(
    $a,
    $b,
);
foo(
    $a,
    $b,
);
new Foo(1,
    2, );
$x->bar(1, );
"#
    );
}

#[test]
fn require_comma_call_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInCallSniff"#,
            r#"{"enable": false}"#,
            DISALLOW_COMMA_CALL_ALL_INPUT,
        ),
        DISALLOW_COMMA_CALL_ALL_INPUT
    );
}

const DISALLOW_COMMA_DECLARATION_ALL_INPUT: &str = r#"<?php
function a($a, $b,) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b, ) => 1;
$g = function ($a,
    $b, ) use ($c, ) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d
) {};
"#;

#[test]
fn disallow_comma_declaration_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInDeclarationSniff"#,
            r#"{"onlySingleLine": false}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b) {}
function b(
    $a,
    $b
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b) => 1;
$g = function ($a,
    $b) use ($c, ) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d
) {};
"#
    );
}

#[test]
fn disallow_comma_declaration_single_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInDeclarationSniff"#,
            r#"{"onlySingleLine": true}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b) => 1;
$g = function ($a,
    $b, ) use ($c, ) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d
) {};
"#
    );
}

#[test]
fn require_comma_declaration_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInDeclarationSniff"#,
            r#"{"enable": true}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b,) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b,
) {}
$f = fn ($a, $b, ) => 1;
$g = function ($a,
    $b, ) use ($c, ) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d
) {};
"#
    );
}

#[test]
fn require_comma_declaration_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInDeclarationSniff"#,
            r#"{"enable": false}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        DISALLOW_COMMA_DECLARATION_ALL_INPUT
    );
}

#[test]
fn disallow_comma_closure_use_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInClosureUseSniff"#,
            r#"{"onlySingleLine": false}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b,) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b, ) => 1;
$g = function ($a,
    $b, ) use ($c) {};
$h = function () use (
    $c,
    $d
) {};
$i = function () use (
    $c,
    $d
) {};
"#
    );
}

#[test]
fn disallow_comma_closure_use_single_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\DisallowTrailingCommaInClosureUseSniff"#,
            r#"{"onlySingleLine": true}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b,) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b, ) => 1;
$g = function ($a,
    $b, ) use ($c) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d
) {};
"#
    );
}

#[test]
fn require_comma_closure_use_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInClosureUseSniff"#,
            r#"{"enable": true}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        r#"<?php
function a($a, $b,) {}
function b(
    $a,
    $b,
) {}
function c(
    $a,
    $b
) {}
$f = fn ($a, $b, ) => 1;
$g = function ($a,
    $b, ) use ($c, ) {};
$h = function () use (
    $c,
    $d,
) {};
$i = function () use (
    $c,
    $d,
) {};
"#
    );
}

#[test]
fn require_comma_closure_use_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireTrailingCommaInClosureUseSniff"#,
            r#"{"enable": false}"#,
            DISALLOW_COMMA_DECLARATION_ALL_INPUT,
        ),
        DISALLOW_COMMA_DECLARATION_ALL_INPUT
    );
}

const REQUIRE_ARROW_FUNCTION_NESTED_INPUT: &str = r#"<?php
$a = function ($x) {
    return $x + 1;
};
$b = function ($x) use ($y) {
    return function ($z) use ($x) {
        return $z + $x;
    };
};
$c = function ($x) {
    return fn ($z) => $z + $x;
};
$d = function ($x) {
    return array_map(function ($i) { return $i * 2; }, $x);
};
"#;

#[test]
fn require_arrow_function_nested() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff"#,
            r#"{"allowNested": true}"#,
            REQUIRE_ARROW_FUNCTION_NESTED_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x + 1;
$b = fn ($x) => fn ($z) => $z + $x;
$c = fn ($x) => fn ($z) => $z + $x;
$d = fn ($x) => array_map(fn ($i) => $i * 2, $x);
"#
    );
}

#[test]
fn require_arrow_function_not_nested() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff"#,
            r#"{"allowNested": false}"#,
            REQUIRE_ARROW_FUNCTION_NESTED_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x + 1;
$b = function ($x) use ($y) {
    return fn ($z) => $z + $x;
};
$c = function ($x) {
    return fn ($z) => $z + $x;
};
$d = function ($x) {
    return array_map(fn ($i) => $i * 2, $x);
};
"#
    );
}

#[test]
fn require_arrow_function_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff"#,
            r#"{"enable": false}"#,
            REQUIRE_ARROW_FUNCTION_NESTED_INPUT,
        ),
        REQUIRE_ARROW_FUNCTION_NESTED_INPUT
    );
}

#[test]
fn require_arrow_function_enabled_not_nested() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireArrowFunctionSniff"#,
            r#"{"enable": true, "allowNested": false}"#,
            REQUIRE_ARROW_FUNCTION_NESTED_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x + 1;
$b = function ($x) use ($y) {
    return fn ($z) => $z + $x;
};
$c = function ($x) {
    return fn ($z) => $z + $x;
};
$d = function ($x) {
    return array_map(fn ($i) => $i * 2, $x);
};
"#
    );
}

const ARROW_DECLARATION_NO_SPACES_INPUT: &str = r#"<?php
$a = fn($x)=>$x;
$b = fn   ($x)   =>   $x;
$c = fn ($x): int => $x;
$d = fn ($x) : ?Foo
    => $x;
$e = fn
    ($x)
    =>
    $x;
$f = fn &($x):int=>$x;
$g = fn ($x) /* c */ => /* d */ $x;
$h = fn ($x) // c
    => $x;
$i = static fn ($x): array|null => fn ($y): int => $y;
"#;

#[test]
fn arrow_declaration_no_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"spacesCountAfterKeyword": 0, "spacesCountBeforeArrow": 0, "spacesCountAfterArrow": 0}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn($x)=>$x;
$b = fn($x)=>$x;
$c = fn($x): int=>$x;
$d = fn($x) : ?Foo=>$x;
$e = fn($x)=>$x;
$f = fn&($x):int=>$x;
$g = fn($x) /* c */=>/* d */ $x;
$h = fn($x) // c
=>$x;
$i = static fn($x): array|null=>fn($y): int=>$y;
"#
    );
}

#[test]
fn arrow_declaration_two_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"spacesCountAfterKeyword": 2, "spacesCountBeforeArrow": 3, "spacesCountAfterArrow": 4}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn  ($x)   =>	$x;
$b = fn  ($x)   =>	$x;
$c = fn  ($x): int   =>	$x;
$d = fn  ($x) : ?Foo   =>	$x;
$e = fn  ($x)   =>	$x;
$f = fn  &($x):int   =>	$x;
$g = fn  ($x) /* c */   =>	/* d */ $x;
$h = fn  ($x) // c
   =>	$x;
$i = static fn  ($x): array|null   =>	fn  ($y): int   =>	$y;
"#
    );
}

#[test]
fn arrow_declaration_after_keyword_zero() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"spacesCountAfterKeyword": 0}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn($x) => $x;
$b = fn($x) => $x;
$c = fn($x): int => $x;
$d = fn($x) : ?Foo => $x;
$e = fn($x) => $x;
$f = fn&($x):int => $x;
$g = fn($x) /* c */ => /* d */ $x;
$h = fn($x) // c
 => $x;
$i = static fn($x): array|null => fn($y): int => $y;
"#
    );
}

#[test]
fn arrow_declaration_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"allowMultiLine": true}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x;
$b = fn ($x) => $x;
$c = fn ($x): int => $x;
$d = fn ($x) : ?Foo
    => $x;
$e = fn
    ($x)
    =>
    $x;
$f = fn &($x):int => $x;
$g = fn ($x) /* c */ => /* d */ $x;
$h = fn ($x) // c
 => $x;
$i = static fn ($x): array|null => fn ($y): int => $y;
"#
    );
}

#[test]
fn arrow_declaration_multi_line_no_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"allowMultiLine": true, "spacesCountAfterKeyword": 0, "spacesCountBeforeArrow": 0}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn($x)=> $x;
$b = fn($x)=> $x;
$c = fn($x): int=> $x;
$d = fn($x) : ?Foo
    => $x;
$e = fn
    ($x)
    =>
    $x;
$f = fn&($x):int=> $x;
$g = fn($x) /* c */=> /* d */ $x;
$h = fn($x) // c
=> $x;
$i = static fn($x): array|null=> fn($y): int=> $y;
"#
    );
}

#[test]
fn arrow_declaration_no_return_type() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"disallowReturnTypeHint": true}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x;
$b = fn ($x) => $x;
$c = fn ($x) => $x;
$d = fn ($x) => $x;
$e = fn ($x) => $x;
$f = fn &($x) => $x;
$g = fn ($x) /* c */ => /* d */ $x;
$h = fn ($x) // c
 => $x;
$i = static fn ($x) => fn ($y) => $y;
"#
    );
}

#[test]
fn arrow_declaration_no_return_type_no_space() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"disallowReturnTypeHint": true, "spacesCountBeforeArrow": 0, "allowMultiLine": true}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn ($x)=> $x;
$b = fn ($x)=> $x;
$c = fn ($x)=> $x;
$d = fn ($x)=> $x;
$e = fn
    ($x)
    =>
    $x;
$f = fn &($x)=> $x;
$g = fn ($x) /* c */=> /* d */ $x;
$h = fn ($x) // c
=> $x;
$i = static fn ($x)=> fn ($y)=> $y;
"#
    );
}

#[test]
fn arrow_declaration_count_not_a_number() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"spacesCountAfterKeyword": "x", "spacesCountBeforeArrow": null, "spacesCountAfterArrow": 2.0}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn ($x) =>  $x;
$b = fn ($x) =>  $x;
$c = fn ($x): int =>  $x;
$d = fn ($x) : ?Foo =>  $x;
$e = fn ($x) =>  $x;
$f = fn &($x):int =>  $x;
$g = fn ($x) /* c */ =>  /* d */ $x;
$h = fn ($x) // c
 =>  $x;
$i = static fn ($x): array|null =>  fn ($y): int =>  $y;
"#
    );
}

#[test]
fn arrow_declaration_not_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"#,
            r#"{"allowMultiLine": false, "disallowReturnTypeHint": false}"#,
            ARROW_DECLARATION_NO_SPACES_INPUT,
        ),
        r#"<?php
$a = fn ($x) => $x;
$b = fn ($x) => $x;
$c = fn ($x): int => $x;
$d = fn ($x) : ?Foo => $x;
$e = fn ($x) => $x;
$f = fn &($x):int => $x;
$g = fn ($x) /* c */ => /* d */ $x;
$h = fn ($x) // c
 => $x;
$i = static fn ($x): array|null => fn ($y): int => $y;
"#
    );
}

const NEGATION_SPACING_INPUT: &str = r#"<?php
$a = - $b;
$c = -$d;
$e = $f - $g;
$h = [-  1, - 2, -3];
return -
    $x;
$i = -	$j;
foo(-   $m, $n -$o);
"#;

#[test]
fn negation_spacing_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff"#,
            r#"{"spacesCount": 0}"#,
            NEGATION_SPACING_INPUT,
        ),
        r#"<?php
$a = -$b;
$c = -$d;
$e = $f - $g;
$h = [-1, -2, -3];
return -$x;
$i = -$j;
foo(-$m, $n -$o);
"#
    );
}

#[test]
fn negation_spacing_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff"#,
            r#"{"spacesCount": 1}"#,
            NEGATION_SPACING_INPUT,
        ),
        r#"<?php
$a = - $b;
$c = - $d;
$e = $f - $g;
$h = [- 1, - 2, - 3];
return -
    $x;
$i = - $j;
foo(- $m, $n -$o);
"#
    );
}

#[test]
fn negation_spacing_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff"#,
            r#"{"spacesCount": 2}"#,
            NEGATION_SPACING_INPUT,
        ),
        r#"<?php
$a = -  $b;
$c = -  $d;
$e = $f - $g;
$h = [-  1, -  2, -  3];
return - 
    $x;
$i = -	$j;
foo(-  $m, $n -$o);
"#
    );
}

#[test]
fn negation_spacing_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff"#,
            r#"{"spacesCount": 5}"#,
            NEGATION_SPACING_INPUT,
        ),
        r#"<?php
$a = -   $b;
$c = -  $d;
$e = $f - $g;
$h = [-    1, -   2, -  3];
return -  
    $x;
$i = -  	$j;
foo(-     $m, $n -$o);
"#
    );
}

const SPREAD_SPACING_INPUT: &str = r#"<?php
foo(...$a);
foo(... $b);
foo(...   $c);
function bar(int ...$d) {}
function baz(int ...   $e) {}
$f = [...$g, ...	$h, ...
    $i];
$j = strlen(...);
"#;

#[test]
fn spread_spacing_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"#,
            r#"{"spacesCountAfterOperator": 0}"#,
            SPREAD_SPACING_INPUT,
        ),
        r#"<?php
foo(...$a);
foo(...$b);
foo(...$c);
function bar(int ...$d) {}
function baz(int ...$e) {}
$f = [...$g, ...$h, ...$i];
$j = strlen(...);
"#
    );
}

#[test]
fn spread_spacing_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"#,
            r#"{"spacesCountAfterOperator": 1}"#,
            SPREAD_SPACING_INPUT,
        ),
        r#"<?php
foo(... $a);
foo(... $b);
foo(... $c);
function bar(int ... $d) {}
function baz(int ... $e) {}
$f = [... $g, ... $h, ... $i];
$j = strlen(... );
"#
    );
}

#[test]
fn spread_spacing_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"#,
            r#"{"spacesCountAfterOperator": 2}"#,
            SPREAD_SPACING_INPUT,
        ),
        r#"<?php
foo(...  $a);
foo(...  $b);
foo(...  $c);
function bar(int ...  $d) {}
function baz(int ...  $e) {}
$f = [...  $g, ...  $h, ...  $i];
$j = strlen(...  );
"#
    );
}

#[test]
fn spread_spacing_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"#,
            r#"{"spacesCountAfterOperator": 4}"#,
            SPREAD_SPACING_INPUT,
        ),
        r#"<?php
foo(...	$a);
foo(...	$b);
foo(...	$c);
function bar(int ...	$d) {}
function baz(int ...	$e) {}
$f = [...	$g, ...	$h, ...	$i];
$j = strlen(...	);
"#
    );
}

#[test]
fn spread_spacing_6() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Operators\SpreadOperatorSpacingSniff"#,
            r#"{"spacesCountAfterOperator": 6}"#,
            SPREAD_SPACING_INPUT,
        ),
        r#"<?php
foo(...	  $a);
foo(...	  $b);
foo(...	  $c);
function bar(int ...	  $d) {}
function baz(int ...	  $e) {}
$f = [...	  $g, ...	  $h, ...	  $i];
$j = strlen(...	  );
"#
    );
}

const REFERENCE_SPACING_INPUT: &str = r#"<?php
function a(&$b, & $c, &   $d) {}
$e = &$f;
$g = & $h;
$i = [&$j, &  $k];
foreach ($l as &$m) {}
foreach ($l as & $m) {}
$n = function () use (&$o, & $p) {};
$q = $r & $s;
function & t() {}
$u = fn &($x) => $x;
$v = &
    $w;
"#;

#[test]
fn reference_spacing_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff"#,
            r#"{"spacesCountAfterReference": 0}"#,
            REFERENCE_SPACING_INPUT,
        ),
        r#"<?php
function a(&$b, &$c, &$d) {}
$e = &$f;
$g = &$h;
$i = [&$j, &$k];
foreach ($l as &$m) {}
foreach ($l as &$m) {}
$n = function () use (&$o, &$p) {};
$q = $r & $s;
function &t() {}
$u = fn &($x) => $x;
$v = &$w;
"#
    );
}

#[test]
fn reference_spacing_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff"#,
            r#"{"spacesCountAfterReference": 1}"#,
            REFERENCE_SPACING_INPUT,
        ),
        r#"<?php
function a(& $b, & $c, & $d) {}
$e = & $f;
$g = & $h;
$i = [& $j, & $k];
foreach ($l as & $m) {}
foreach ($l as & $m) {}
$n = function () use (& $o, & $p) {};
$q = $r & $s;
function & t() {}
$u = fn & ($x) => $x;
$v = & $w;
"#
    );
}

#[test]
fn reference_spacing_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff"#,
            r#"{"spacesCountAfterReference": 2}"#,
            REFERENCE_SPACING_INPUT,
        ),
        r#"<?php
function a(&  $b, &  $c, &  $d) {}
$e = &  $f;
$g = &  $h;
$i = [&  $j, &  $k];
foreach ($l as &  $m) {}
foreach ($l as &  $m) {}
$n = function () use (&  $o, &  $p) {};
$q = $r & $s;
function &  t() {}
$u = fn &  ($x) => $x;
$v = &  $w;
"#
    );
}

#[test]
fn reference_spacing_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\ReferenceSpacingSniff"#,
            r#"{"spacesCountAfterReference": 4}"#,
            REFERENCE_SPACING_INPUT,
        ),
        r#"<?php
function a(&	$b, &	$c, &	$d) {}
$e = &	$f;
$g = &	$h;
$i = [&	$j, &	$k];
foreach ($l as &	$m) {}
foreach ($l as &	$m) {}
$n = function () use (&	$o, &	$p) {};
$q = $r & $s;
function &	t() {}
$u = fn &	($x) => $x;
$v = &	$w;
"#
    );
}

const RETURN_TYPE_SPACING_INPUT: &str = r#"<?php
function a(): int {}
function b() : int {}
function c()   :   ?int {}
function d():int {}
function e() /* c */ : int {}
function f() /* c */: ? int {}
function g()
    : int {}
function h() // c
    : int {}
function i()	: int {}
$j = fn ()  :  int => 1;
$k = function () use ($l)  : ?  int {};
abstract class M { abstract function n()   : static; }
"#;

#[test]
fn return_type_spacing_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 0}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a(): int {}
function b(): int {}
function c(): ?int {}
function d(): int {}
function e(): int {}
function f(): ?int {}
function g(): int {}
function h(): int {}
function i(): int {}
$j = fn (): int => 1;
$k = function () use ($l): ?int {};
abstract class M { abstract function n(): static; }
"#
    );
}

#[test]
fn return_type_spacing_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 1}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a() : int {}
function b() : int {}
function c() : ?int {}
function d() : int {}
function e() /* c */ : int {}
function f() : ?int {}
function g()
 : int {}
function h() // c
 : int {}
function i() : int {}
$j = fn () : int => 1;
$k = function () use ($l) : ?int {};
abstract class M { abstract function n() : static; }
"#
    );
}

#[test]
fn return_type_spacing_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 2}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a()  : int {}
function b()  : int {}
function c()  : ?int {}
function d()  : int {}
function e() /* c */  : int {}
function f()  : ?int {}
function g()
  : int {}
function h() // c
  : int {}
function i()  : int {}
$j = fn ()  : int => 1;
$k = function () use ($l)  : ?int {};
abstract class M { abstract function n()  : static; }
"#
    );
}

#[test]
fn return_type_spacing_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 4}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a()	: int {}
function b()	: int {}
function c()	: ?int {}
function d()	: int {}
function e() /* c */	: int {}
function f() 	: ?int {}
function g()
    : int {}
function h() // c
    : int {}
function i()	: int {}
$j = fn ()	: int => 1;
$k = function () use ($l)	: ?int {};
abstract class M { abstract function n()	: static; }
"#
    );
}

#[test]
fn return_type_spacing_text_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": "2"}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a()  : int {}
function b()  : int {}
function c()  : ?int {}
function d()  : int {}
function e() /* c */  : int {}
function f()  : ?int {}
function g()
  : int {}
function h() // c
  : int {}
function i()  : int {}
$j = fn ()  : int => 1;
$k = function () use ($l)  : ?int {};
abstract class M { abstract function n()  : static; }
"#
    );
}

#[test]
fn return_type_spacing_text_x() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"#,
            r#"{"spacesCountBeforeColon": "x"}"#,
            RETURN_TYPE_SPACING_INPUT,
        ),
        r#"<?php
function a(): int {}
function b(): int {}
function c(): ?int {}
function d(): int {}
function e(): int {}
function f(): ?int {}
function g(): int {}
function h(): int {}
function i(): int {}
$j = fn (): int => 1;
$k = function () use ($l): ?int {};
abstract class M { abstract function n(): static; }
"#
    );
}

const NAMESPACE_SPACING_INPUT: &str = r#"<?php
namespace A;
use B;
"#;

#[test]
fn namespace_spacing_0_0_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT,
        ),
        NAMESPACE_SPACING_INPUT
    );
}

const NAMESPACE_SPACING_INPUT_2: &str = r#"<?php

namespace A;

use B;
"#;

#[test]
fn namespace_spacing_0_0_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_2,
        ),
        r#"<?php
namespace A;
use B;
"#
    );
}

const NAMESPACE_SPACING_INPUT_3: &str = r#"<?php


// comment
namespace A;



class C {}
"#;

#[test]
fn namespace_spacing_0_0_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment
namespace A;
class C {}
"#
    );
}

const NAMESPACE_SPACING_INPUT_4: &str = r#"<?php declare(strict_types=1);
namespace A {
    $a = namespace\foo();
}


namespace B {
}
"#;

#[test]
fn namespace_spacing_0_0_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);
namespace A {
    $a = namespace\foo();
}
namespace B {
}
"#
    );
}

const NAMESPACE_SPACING_INPUT_5: &str = r#"<?php
/** doc */

namespace A;
# hash
use B;
"#;

#[test]
fn namespace_spacing_0_0_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_5,
        ),
        r#"<?php
/** doc */
namespace A;
# hash
use B;
"#
    );
}

#[test]
fn namespace_spacing_1_1_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 1, "linesCountAfterNamespace": 1}"#,
            NAMESPACE_SPACING_INPUT,
        ),
        r#"<?php

namespace A;

use B;
"#
    );
}

#[test]
fn namespace_spacing_1_1_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 1, "linesCountAfterNamespace": 1}"#,
            NAMESPACE_SPACING_INPUT_2,
        ),
        NAMESPACE_SPACING_INPUT_2
    );
}

#[test]
fn namespace_spacing_1_1_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 1, "linesCountAfterNamespace": 1}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment

namespace A;

class C {}
"#
    );
}

#[test]
fn namespace_spacing_1_1_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 1, "linesCountAfterNamespace": 1}"#,
            NAMESPACE_SPACING_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);

namespace A {
    $a = namespace\foo();
}

namespace B {
}
"#
    );
}

#[test]
fn namespace_spacing_1_1_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 1, "linesCountAfterNamespace": 1}"#,
            NAMESPACE_SPACING_INPUT_5,
        ),
        r#"<?php
/** doc */

namespace A;

# hash
use B;
"#
    );
}

#[test]
fn namespace_spacing_2_0_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 2, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT,
        ),
        r#"<?php


namespace A;
use B;
"#
    );
}

#[test]
fn namespace_spacing_2_0_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 2, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_2,
        ),
        r#"<?php


namespace A;
use B;
"#
    );
}

#[test]
fn namespace_spacing_2_0_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 2, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment


namespace A;
class C {}
"#
    );
}

#[test]
fn namespace_spacing_2_0_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 2, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);


namespace A {
    $a = namespace\foo();
}


namespace B {
}
"#
    );
}

#[test]
fn namespace_spacing_2_0_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 2, "linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_5,
        ),
        r#"<?php
/** doc */


namespace A;
# hash
use B;
"#
    );
}

#[test]
fn namespace_spacing_0_2_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 2}"#,
            NAMESPACE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;


use B;
"#
    );
}

#[test]
fn namespace_spacing_0_2_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 2}"#,
            NAMESPACE_SPACING_INPUT_2,
        ),
        r#"<?php
namespace A;


use B;
"#
    );
}

#[test]
fn namespace_spacing_0_2_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 2}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment
namespace A;


class C {}
"#
    );
}

#[test]
fn namespace_spacing_0_2_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 2}"#,
            NAMESPACE_SPACING_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);
namespace A {
    $a = namespace\foo();
}
namespace B {
}
"#
    );
}

#[test]
fn namespace_spacing_0_2_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0, "linesCountAfterNamespace": 2}"#,
            NAMESPACE_SPACING_INPUT_5,
        ),
        r#"<?php
/** doc */
namespace A;


# hash
use B;
"#
    );
}

#[test]
fn namespace_spacing_3_3_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 3, "linesCountAfterNamespace": 3}"#,
            NAMESPACE_SPACING_INPUT,
        ),
        r#"<?php



namespace A;



use B;
"#
    );
}

#[test]
fn namespace_spacing_3_3_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 3, "linesCountAfterNamespace": 3}"#,
            NAMESPACE_SPACING_INPUT_2,
        ),
        r#"<?php



namespace A;



use B;
"#
    );
}

#[test]
fn namespace_spacing_3_3_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 3, "linesCountAfterNamespace": 3}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment



namespace A;



class C {}
"#
    );
}

#[test]
fn namespace_spacing_3_3_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 3, "linesCountAfterNamespace": 3}"#,
            NAMESPACE_SPACING_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);



namespace A {
    $a = namespace\foo();
}



namespace B {
}
"#
    );
}

#[test]
fn namespace_spacing_3_3_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 3, "linesCountAfterNamespace": 3}"#,
            NAMESPACE_SPACING_INPUT_5,
        ),
        r#"<?php
/** doc */



namespace A;



# hash
use B;
"#
    );
}

#[test]
fn namespace_spacing_before_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountBeforeNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment
namespace A;

class C {}
"#
    );
}

#[test]
fn namespace_spacing_after_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"#,
            r#"{"linesCountAfterNamespace": 0}"#,
            NAMESPACE_SPACING_INPUT_3,
        ),
        r#"<?php


// comment

namespace A;
class C {}
"#
    );
}

const USE_SPACING_INPUT: &str = r#"<?php
namespace A;
use B;
use C;
use function d;
use function e;
use const F;
class G {}
"#;

#[test]
fn use_spacing_0_0_0_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 0}"#,
            USE_SPACING_INPUT,
        ),
        USE_SPACING_INPUT
    );
}

const USE_SPACING_INPUT_2: &str = r#"<?php

namespace A;

use B;

use C;


use function d;

use function e;
use const F;
use const H;



class G {}
"#;

#[test]
fn use_spacing_0_0_0_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 0}"#,
            USE_SPACING_INPUT_2,
        ),
        r#"<?php

namespace A;
use B;
use C;
use function d;

use function e;
use const F;
use const H;
class G {}
"#
    );
}

const USE_SPACING_INPUT_3: &str = r#"<?php

namespace A;

// first
use B;
use function d;
use C;
use const F;
use function e;

function x() {}

namespace B;
use Z;
function y() {}
"#;

#[test]
fn use_spacing_0_0_0_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 0}"#,
            USE_SPACING_INPUT_3,
        ),
        r#"<?php

namespace A;
// first
use B;
use function d;
use C;
use const F;
use function e;
function x() {}

namespace B;
use Z;
function y() {}
"#
    );
}

#[test]
fn use_spacing_1_0_1_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;

use B;
use C;
use function d;
use function e;
use const F;

class G {}
"#
    );
}

#[test]
fn use_spacing_1_0_1_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT_2,
        ),
        r#"<?php

namespace A;

use B;
use C;
use function d;

use function e;
use const F;
use const H;

class G {}
"#
    );
}

#[test]
fn use_spacing_1_0_1_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 0, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT_3,
        ),
        r#"<?php

namespace A;

// first
use B;
use function d;
use C;
use const F;
use function e;

function x() {}

namespace B;

use Z;

function y() {}
"#
    );
}

#[test]
fn use_spacing_1_1_1_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;

use B;
use C;

use function d;
use function e;

use const F;

class G {}
"#
    );
}

#[test]
fn use_spacing_1_1_1_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT_2,
        ),
        r#"<?php

namespace A;

use B;
use C;

use function d;

use function e;

use const F;
use const H;

class G {}
"#
    );
}

#[test]
fn use_spacing_1_1_1_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 1, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 1}"#,
            USE_SPACING_INPUT_3,
        ),
        r#"<?php

namespace A;

// first
use B;

use function d;

use C;

use const F;

use function e;

function x() {}

namespace B;

use Z;

function y() {}
"#
    );
}

#[test]
fn use_spacing_2_2_2_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2, "linesCountBetweenUseTypes": 2, "linesCountAfterLastUse": 2}"#,
            USE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;


use B;
use C;


use function d;
use function e;


use const F;


class G {}
"#
    );
}

#[test]
fn use_spacing_2_2_2_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2, "linesCountBetweenUseTypes": 2, "linesCountAfterLastUse": 2}"#,
            USE_SPACING_INPUT_2,
        ),
        r#"<?php

namespace A;


use B;
use C;


use function d;

use function e;


use const F;
use const H;


class G {}
"#
    );
}

#[test]
fn use_spacing_2_2_2_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2, "linesCountBetweenUseTypes": 2, "linesCountAfterLastUse": 2}"#,
            USE_SPACING_INPUT_3,
        ),
        r#"<?php

namespace A;


// first
use B;


use function d;


use C;


use const F;


use function e;


function x() {}

namespace B;


use Z;


function y() {}
"#
    );
}

#[test]
fn use_spacing_0_1_3_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 3}"#,
            USE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;
use B;
use C;

use function d;
use function e;

use const F;



class G {}
"#
    );
}

#[test]
fn use_spacing_0_1_3_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 3}"#,
            USE_SPACING_INPUT_2,
        ),
        r#"<?php

namespace A;
use B;
use C;

use function d;

use function e;

use const F;
use const H;



class G {}
"#
    );
}

#[test]
fn use_spacing_0_1_3_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0, "linesCountBetweenUseTypes": 1, "linesCountAfterLastUse": 3}"#,
            USE_SPACING_INPUT_3,
        ),
        r#"<?php

namespace A;
// first
use B;

use function d;

use C;

use const F;

use function e;



function x() {}

namespace B;
use Z;



function y() {}
"#
    );
}

#[test]
fn use_spacing_between_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"#,
            r#"{"linesCountBetweenUseTypes": 1}"#,
            USE_SPACING_INPUT,
        ),
        r#"<?php
namespace A;

use B;
use C;

use function d;
use function e;

use const F;

class G {}
"#
    );
}

const DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT: &str = r#"<?php
$a  =  1;
$bb   = 2;
$c = [
    'a'   => 1,
    'bbb' =>  2,
];
function f(int  $a, string   $b, &  $c, int ...  $d) {}
$g = fn (int  $x)  =>  $x;
$h = function (int  $x) use ($a,  $b) {};
foo($a,  $b);
$m = match ($a) {
    1    => 'a',
    22   =>  'b',
    default  => 'c',
};
/**
 * Some  text  here
 *   indented  text
 * @param int    $a   description  here
 * @param string $b   other
 *
 * @return  int
 */
function k($a,  $b) {}
/** @var  int  $x  */
$x  .=  1;
// plain  comment
/* block  comment */
$y = $a  ??=  2;
"#;

#[test]
fn duplicate_spaces_beforeassignment() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesBeforeAssignment": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a  = 1;
$bb   = 2;
$c = [
    'a'   => 1,
    'bbb' => 2,
];
function f(int $a, string $b, & $c, int ... $d) {}
$g = fn (int $x) => $x;
$h = function (int $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1 => 'a',
    22 => 'b',
    default => 'c',
};
/**
 * Some text here
 *   indented text
 * @param int $a description here
 * @param string $b other
 *
 * @return int
 */
function k($a, $b) {}
/** @var int $x */
$x  .= 1;
// plain  comment
/* block  comment */
$y = $a  ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_inannotation() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesInAnnotation": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a = 1;
$bb = 2;
$c = [
    'a' => 1,
    'bbb' => 2,
];
function f(int $a, string $b, & $c, int ... $d) {}
$g = fn (int $x) => $x;
$h = function (int $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1 => 'a',
    22 => 'b',
    default => 'c',
};
/**
 * Some text here
 *   indented text
 * @param int    $a   description  here
 * @param string $b   other
 *
 * @return  int
 */
function k($a, $b) {}
/** @var  int $x */
$x .= 1;
// plain  comment
/* block  comment */
$y = $a ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_incomment() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesInComment": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a = 1;
$bb = 2;
$c = [
    'a' => 1,
    'bbb' => 2,
];
function f(int $a, string $b, & $c, int ... $d) {}
$g = fn (int $x) => $x;
$h = function (int $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1 => 'a',
    22 => 'b',
    default => 'c',
};
/**
 * Some  text  here
 *   indented  text
 * @param int    $a   description  here
 * @param string $b   other
 *
 * @return  int
 */
function k($a, $b) {}
/** @var  int  $x  */
$x .= 1;
// plain  comment
/* block  comment */
$y = $a ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_inparameters() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesInParameters": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a = 1;
$bb = 2;
$c = [
    'a' => 1,
    'bbb' => 2,
];
function f(int  $a, string   $b, &  $c, int ...  $d) {}
$g = fn (int  $x) => $x;
$h = function (int  $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1 => 'a',
    22 => 'b',
    default => 'c',
};
/**
 * Some text here
 *   indented text
 * @param int $a description here
 * @param string $b other
 *
 * @return int
 */
function k($a,  $b) {}
/** @var int $x */
$x .= 1;
// plain  comment
/* block  comment */
$y = $a ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_inmatch() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesInMatch": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a = 1;
$bb = 2;
$c = [
    'a' => 1,
    'bbb' => 2,
];
function f(int $a, string $b, & $c, int ... $d) {}
$g = fn (int $x) => $x;
$h = function (int $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1    => 'a',
    22   => 'b',
    default  => 'c',
};
/**
 * Some text here
 *   indented text
 * @param int $a description here
 * @param string $b other
 *
 * @return int
 */
function k($a, $b) {}
/** @var int $x */
$x .= 1;
// plain  comment
/* block  comment */
$y = $a ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_all_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesBeforeAssignment": true, "ignoreSpacesInAnnotation": true, "ignoreSpacesInComment": true, "ignoreSpacesInParameters": true, "ignoreSpacesInMatch": true}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a  = 1;
$bb   = 2;
$c = [
    'a'   => 1,
    'bbb' => 2,
];
function f(int  $a, string   $b, &  $c, int ...  $d) {}
$g = fn (int  $x) => $x;
$h = function (int  $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1    => 'a',
    22   => 'b',
    default  => 'c',
};
/**
 * Some  text  here
 *   indented  text
 * @param int    $a   description  here
 * @param string $b   other
 *
 * @return  int
 */
function k($a,  $b) {}
/** @var  int  $x  */
$x  .= 1;
// plain  comment
/* block  comment */
$y = $a  ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_none_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesBeforeAssignment": false, "ignoreSpacesInComment": false}"#,
            DUPLICATE_SPACES_BEFOREASSIGNMENT_INPUT,
        ),
        r#"<?php
$a = 1;
$bb = 2;
$c = [
    'a' => 1,
    'bbb' => 2,
];
function f(int $a, string $b, & $c, int ... $d) {}
$g = fn (int $x) => $x;
$h = function (int $x) use ($a, $b) {};
foo($a, $b);
$m = match ($a) {
    1 => 'a',
    22 => 'b',
    default => 'c',
};
/**
 * Some text here
 *   indented text
 * @param int $a description here
 * @param string $b other
 *
 * @return int
 */
function k($a, $b) {}
/** @var int $x */
$x .= 1;
// plain  comment
/* block  comment */
$y = $a ??= 2;
"#
    );
}

#[test]
fn duplicate_spaces_tabs() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"#,
            r#"{"ignoreSpacesInParameters": true}"#,
            r#"<?php
$a		=  1;
function f(int		$a,  $b) {
	$c  =	 2;
}
"#,
        ),
        r#"<?php
$a = 1;
function f(int		$a,  $b) {
	$c = 2;
}
"#
    );
}

const SORTED_USES_PSR_INPUT: &str = r#"<?php
namespace A;

use Zeta\Foo;
use function zeta\bar;
use const ZETA\BAZ;
use alpha\Foo as AlphaFoo;
use Alpha\Bar;
use function alpha\qux;
use const ALPHA\QUX;
use Beta;
"#;

#[test]
fn sorted_uses_psr12_true_case_true() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"#,
            r#"{"psr12Compatible": true, "caseSensitive": true}"#,
            SORTED_USES_PSR_INPUT,
        ),
        r#"<?php
namespace A;

use Alpha\Bar;
use Beta;
use Zeta\Foo;
use alpha\Foo as AlphaFoo;
use function alpha\qux;
use function zeta\bar;
use const ALPHA\QUX;
use const ZETA\BAZ;
"#
    );
}

#[test]
fn sorted_uses_psr12_true_case_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"#,
            r#"{"psr12Compatible": true, "caseSensitive": false}"#,
            SORTED_USES_PSR_INPUT,
        ),
        r#"<?php
namespace A;

use Alpha\Bar;
use alpha\Foo as AlphaFoo;
use Beta;
use Zeta\Foo;
use function alpha\qux;
use function zeta\bar;
use const ALPHA\QUX;
use const ZETA\BAZ;
"#
    );
}

#[test]
fn sorted_uses_psr12_false_case_true() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"#,
            r#"{"psr12Compatible": false, "caseSensitive": true}"#,
            SORTED_USES_PSR_INPUT,
        ),
        r#"<?php
namespace A;

use Alpha\Bar;
use Beta;
use Zeta\Foo;
use alpha\Foo as AlphaFoo;
use const ALPHA\QUX;
use const ZETA\BAZ;
use function alpha\qux;
use function zeta\bar;
"#
    );
}

#[test]
fn sorted_uses_psr12_false_case_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"#,
            r#"{"psr12Compatible": false, "caseSensitive": false}"#,
            SORTED_USES_PSR_INPUT,
        ),
        r#"<?php
namespace A;

use Alpha\Bar;
use alpha\Foo as AlphaFoo;
use Beta;
use Zeta\Foo;
use const ALPHA\QUX;
use const ZETA\BAZ;
use function alpha\qux;
use function zeta\bar;
"#
    );
}

#[test]
fn sorted_uses_case_sensitive_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\AlphabeticallySortedUsesSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
use b\C;
use B\D;
use a\E;
use A\F;
"#,
        ),
        r#"<?php
use A\F;
use B\D;
use a\E;
use b\C;
"#
    );
}

const FQ_EXCEPTIONS_SPECIAL_INPUT: &str = r#"<?php
namespace App;

use Foo\BarException;
use Foo\SpecialThing;
use Foo\Ignored\MyException;
use Throwable;
use TypeError;
use Foo\OtherError;

try {
    throw new BarException();
} catch (SpecialThing | MyException $e) {
} catch (Throwable | TypeError | OtherError $e) {
} catch (LocalException | LocalSpecial | LocalIgnoredException $e) {
} catch (\Already\FullException $e) {
}
"#;

#[test]
fn fq_exceptions_special() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"#,
            r#"{"specialExceptionNames": ["Foo\\SpecialThing", "App\\LocalSpecial"]}"#,
            FQ_EXCEPTIONS_SPECIAL_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\BarException;
use Foo\SpecialThing;
use Foo\Ignored\MyException;
use Throwable;
use TypeError;
use Foo\OtherError;

try {
    throw new \Foo\BarException();
} catch (\Foo\SpecialThing | \Foo\Ignored\MyException $e) {
} catch (\Throwable | \TypeError | OtherError $e) {
} catch (\App\LocalException | \App\LocalSpecial | \App\LocalIgnoredException $e) {
} catch (\Already\FullException $e) {
}
"#
    );
}

#[test]
fn fq_exceptions_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"#,
            r#"{"ignoredNames": ["Foo\\Ignored\\MyException", "App\\LocalIgnoredException", "Throwable"]}"#,
            FQ_EXCEPTIONS_SPECIAL_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\BarException;
use Foo\SpecialThing;
use Foo\Ignored\MyException;
use Throwable;
use TypeError;
use Foo\OtherError;

try {
    throw new \Foo\BarException();
} catch (SpecialThing | MyException $e) {
} catch (Throwable | \TypeError | OtherError $e) {
} catch (\App\LocalException | LocalSpecial | LocalIgnoredException $e) {
} catch (\Already\FullException $e) {
}
"#
    );
}

#[test]
fn fq_exceptions_special_and_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"#,
            r#"{"specialExceptionNames": [" Foo\\SpecialThing ", ""], "ignoredNames": ["Foo\\BarException", "TypeError"]}"#,
            FQ_EXCEPTIONS_SPECIAL_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\BarException;
use Foo\SpecialThing;
use Foo\Ignored\MyException;
use Throwable;
use TypeError;
use Foo\OtherError;

try {
    throw new BarException();
} catch (\Foo\SpecialThing | \Foo\Ignored\MyException $e) {
} catch (\Throwable | TypeError | OtherError $e) {
} catch (\App\LocalException | LocalSpecial | \App\LocalIgnoredException $e) {
} catch (\Already\FullException $e) {
}
"#
    );
}

#[test]
fn fq_exceptions_special_with_root() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"#,
            r#"{"specialExceptionNames": ["\\Foo\\SpecialThing"], "ignoredNames": ["\\Foo\\BarException"]}"#,
            FQ_EXCEPTIONS_SPECIAL_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\BarException;
use Foo\SpecialThing;
use Foo\Ignored\MyException;
use Throwable;
use TypeError;
use Foo\OtherError;

try {
    throw new \Foo\BarException();
} catch (SpecialThing | \Foo\Ignored\MyException $e) {
} catch (\Throwable | \TypeError | OtherError $e) {
} catch (\App\LocalException | LocalSpecial | \App\LocalIgnoredException $e) {
} catch (\Already\FullException $e) {
}
"#
    );
}

#[test]
fn fq_exceptions_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedExceptionsSniff"#,
            r#"{"specialExceptionNames": ["Special"], "ignoredNames": ["FooException"]}"#,
            r#"<?php
use A\B\Special;
try {} catch (Special | FooException | BarException $e) {}
new Special();
"#,
        ),
        r#"<?php
use A\B\Special;
try {} catch (Special | FooException | \BarException $e) {}
new Special();
"#
    );
}

const FQ_CONSTANTS_INCLUDE_INPUT: &str = r#"<?php
namespace App;

use const Foo\IMPORTED;

echo PHP_EOL, E_ALL, M_PI, PHP_VERSION, php_eol, IMPORTED, \E_ERROR, true, null;
echo SORT_ASC;
"#;

#[test]
fn fq_constants_include() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff"#,
            r#"{"include": ["PHP_EOL", "M_PI"]}"#,
            FQ_CONSTANTS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use const Foo\IMPORTED;

echo \PHP_EOL, E_ALL, \M_PI, PHP_VERSION, php_eol, IMPORTED, \E_ERROR, true, null;
echo SORT_ASC;
"#
    );
}

#[test]
fn fq_constants_exclude() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff"#,
            r#"{"exclude": ["PHP_EOL", "M_PI", "e_all"]}"#,
            FQ_CONSTANTS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use const Foo\IMPORTED;

echo PHP_EOL, \E_ALL, M_PI, \PHP_VERSION, \php_eol, IMPORTED, \E_ERROR, true, null;
echo \SORT_ASC;
"#
    );
}

#[test]
fn fq_constants_include_and_exclude() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff"#,
            r#"{"include": ["PHP_EOL", "M_PI", "SORT_ASC"], "exclude": ["M_PI"]}"#,
            FQ_CONSTANTS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use const Foo\IMPORTED;

echo \PHP_EOL, E_ALL, M_PI, PHP_VERSION, php_eol, IMPORTED, \E_ERROR, true, null;
echo \SORT_ASC;
"#
    );
}

#[test]
fn fq_constants_empty_lists() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalConstantsSniff"#,
            r#"{"include": [], "exclude": [""]}"#,
            FQ_CONSTANTS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use const Foo\IMPORTED;

echo \PHP_EOL, \E_ALL, \M_PI, \PHP_VERSION, \php_eol, IMPORTED, \E_ERROR, true, null;
echo \SORT_ASC;
"#
    );
}

const FQ_FUNCTIONS_INCLUDE_INPUT: &str = r#"<?php
namespace App;

use function Foo\imported;

echo strlen($a), count($b), Strlen($a), array_map($f, $b), imported(), \trim($a), in_array(1, $b);
$x->strlen();
Foo::count();
"#;

#[test]
fn fq_functions_include() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"#,
            r#"{"include": ["strlen", "ARRAY_MAP"]}"#,
            FQ_FUNCTIONS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\imported;

echo \strlen($a), count($b), \Strlen($a), \array_map($f, $b), imported(), \trim($a), in_array(1, $b);
$x->strlen();
Foo::count();
"#
    );
}

#[test]
fn fq_functions_exclude() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"#,
            r#"{"exclude": ["STRLEN", "array_map"]}"#,
            FQ_FUNCTIONS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\imported;

echo strlen($a), \count($b), Strlen($a), array_map($f, $b), imported(), \trim($a), \in_array(1, $b);
$x->strlen();
Foo::count();
"#
    );
}

#[test]
fn fq_functions_special() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"#,
            r#"{"includeSpecialFunctions": true}"#,
            FQ_FUNCTIONS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\imported;

echo \strlen($a), \count($b), \Strlen($a), array_map($f, $b), imported(), \trim($a), \in_array(1, $b);
$x->strlen();
Foo::count();
"#
    );
}

#[test]
fn fq_functions_special_and_include() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"#,
            r#"{"includeSpecialFunctions": true, "include": ["array_map"], "exclude": ["count"]}"#,
            FQ_FUNCTIONS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\imported;

echo \strlen($a), count($b), \Strlen($a), \array_map($f, $b), imported(), \trim($a), \in_array(1, $b);
$x->strlen();
Foo::count();
"#
    );
}

#[test]
fn fq_functions_not_special() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedGlobalFunctionsSniff"#,
            r#"{"includeSpecialFunctions": false}"#,
            FQ_FUNCTIONS_INCLUDE_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\imported;

echo \strlen($a), \count($b), \Strlen($a), \array_map($f, $b), imported(), \trim($a), \in_array(1, $b);
$x->strlen();
Foo::count();
"#
    );
}

const FQCN_ANNOTATION_IGNORED_INPUT: &str = r#"<?php
namespace App;

use Foo\Bar;
use Foo\Baz;

class A
{
    /**
     * @param Bar $a
     * @return Baz|null
     * @throws Bar
     * @custom Bar
     * @var Bar::CONST
     */
    public function b($a) {}

    /** @var Local */
    private $c;
}
"#;

#[test]
fn fqcn_annotation_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff"#,
            r#"{"ignoredAnnotationNames": ["@param", "@throws"]}"#,
            FQCN_ANNOTATION_IGNORED_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Foo\Baz;

class A
{
    /**
	 * @param Bar $a
	 * @return \Foo\Baz|null
	 * @throws Bar
	 * @custom Bar
	 * @var \Foo\Bar::CONST
	 */
    public function b($a) {}

    /** @var \App\Local */
    private $c;
}
"#
    );
}

#[test]
fn fqcn_annotation_ignored_trimmed() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff"#,
            r#"{"ignoredAnnotationNames": [" @return ", "", "@var"]}"#,
            FQCN_ANNOTATION_IGNORED_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Foo\Baz;

class A
{
    /**
	 * @param \Foo\Bar $a
	 * @return Baz|null
	 * @throws \Foo\Bar
	 * @custom Bar
	 * @var Bar::CONST
	 */
    public function b($a) {}

    /** @var Local */
    private $c;
}
"#
    );
}

#[test]
fn fqcn_annotation_none_ignored() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff"#,
            r#"{"ignoredAnnotationNames": []}"#,
            FQCN_ANNOTATION_IGNORED_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Foo\Baz;

class A
{
    /**
	 * @param \Foo\Bar $a
	 * @return \Foo\Baz|null
	 * @throws Bar
	 * @custom Bar
	 * @var Bar::CONST
	 */
    public function b($a) {}

    /** @var \App\Local */
    private $c;
}
"#
    );
}

#[test]
fn fqcn_annotation_other_option() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\FullyQualifiedClassNameInAnnotationSniff"#,
            r#"{"x": 1}"#,
            FQCN_ANNOTATION_IGNORED_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Foo\Baz;

class A
{
    /**
	 * @param \Foo\Bar $a
	 * @return \Foo\Baz|null
	 * @throws Bar
	 * @custom Bar
	 * @var Bar::CONST
	 */
    public function b($a) {}

    /** @var \App\Local */
    private $c;
}
"#
    );
}

const UNUSED_USES_SEARCH_ANNOTATIONS_INPUT: &str = r#"<?php
namespace App;

use Foo\Used;
use Foo\InParam;
use Foo\InVar;
use Foo\InThrows;
use Foo\InCustom;
use Foo\Assert;
use Foo\ORM;
use Foo\Unused;
use Foo\InSee;
use Foo\InConst;
use function Foo\inDoc;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#;

#[test]
fn unused_uses_search_annotations() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"#,
            r#"{"searchAnnotations": true}"#,
            UNUSED_USES_SEARCH_ANNOTATIONS_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Used;
use Foo\InParam;
use Foo\InVar;
use Foo\InThrows;
use Foo\InCustom;
use Foo\Assert;
use Foo\ORM;
use Foo\InSee;
use Foo\InConst;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#
    );
}

#[test]
fn unused_uses_no_annotations() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"#,
            r#"{"searchAnnotations": false}"#,
            UNUSED_USES_SEARCH_ANNOTATIONS_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Used;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#
    );
}

#[test]
fn unused_uses_ignored_annotation_names() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"#,
            r#"{"searchAnnotations": true, "ignoredAnnotationNames": ["@Assert\\NotBlank", "@ORM\\Column"]}"#,
            UNUSED_USES_SEARCH_ANNOTATIONS_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Used;
use Foo\InParam;
use Foo\InVar;
use Foo\InThrows;
use Foo\InCustom;
use Foo\Assert;
use Foo\InSee;
use Foo\InConst;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#
    );
}

#[test]
fn unused_uses_ignored_annotations() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"#,
            r#"{"searchAnnotations": true, "ignoredAnnotations": ["@see", "@custom", "@throws", "@var"]}"#,
            UNUSED_USES_SEARCH_ANNOTATIONS_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Used;
use Foo\InParam;
use Foo\Assert;
use Foo\ORM;
use Foo\InConst;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#
    );
}

#[test]
fn unused_uses_ignored_without_search() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\UnusedUsesSniff"#,
            r#"{"ignoredAnnotations": ["@see"]}"#,
            UNUSED_USES_SEARCH_ANNOTATIONS_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Used;

/**
 * Text with Unused in it
 * @see InSee::method()
 * @custom InCustom text
 * @ORM\Column(type="string")
 * @Assert\NotBlank
 */
class A
{
    /**
     * @param InParam $a
     * @throws InThrows
     * @return array<string, InConst::FOO>
     * @uses inDoc
     */
    public function b($a): Used
    {
        /** @var InVar $c */
        $c = 1;
    }
}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT: &str = r#"<?php
class A {}
"#;

#[test]
fn declare_strict_types_config_0_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php declare(strict_types = 1);

class A {}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT_2: &str = r#"<?php

declare(strict_types=1);

class A {}
"#;

#[test]
fn declare_strict_types_config_0_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php declare(strict_types = 1);

class A {}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT_3: &str = r#"<?php declare(strict_types = 1);
class A {}
"#;

#[test]
fn declare_strict_types_config_0_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php declare(strict_types = 1);

class A {}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT_4: &str = r#"<?php
// comment
declare(strict_types  =  0);



class A {}
"#;

#[test]
fn declare_strict_types_config_0_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php declare(strict_types = 1);

class A {}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT_5: &str = r#"<?php

/**
 * Header
 */

declare(ticks=1);
class A {}
"#;

#[test]
fn declare_strict_types_config_0_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php declare(ticks=1, strict_types = 1);

class A {}
"#
    );
}

const DECLARE_STRICT_TYPES_INPUT_6: &str = r#"<?php


declare(strict_types=1) ;
"#;

#[test]
fn declare_strict_types_config_0_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php declare(strict_types = 1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php declare(ticks=1, strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_1_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": true, "spacesCountAroundEqualsSign": 0, "linesCountAfterDeclare": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php declare(strict_types=1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php
declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php
declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php
declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment
declare(strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */
declare(ticks=1, strict_types=1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_2_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 0, "linesCountAfterDeclare": 0, "spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php
declare(strict_types=1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php


declare(strict_types  =  1);


class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php


declare(strict_types  =  1);


class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php


declare(strict_types  =  1);


class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment


declare(strict_types  =  1);


class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */


declare(ticks=1, strict_types  =  1);


class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_3_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": 2, "linesCountAfterDeclare": 2, "spacesCountAroundEqualsSign": 2}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php


declare(strict_types  =  1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_4_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php

declare(strict_types=1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_4_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        DECLARE_STRICT_TYPES_INPUT_2
    );
}

#[test]
fn declare_strict_types_config_4_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php

declare(strict_types=1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_4_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment

declare(strict_types=1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_4_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */

declare(ticks=1, strict_types=1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_4_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"spacesCountAroundEqualsSign": 0}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php

declare(strict_types=1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php

declare(strict_types = 1);



class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php

declare(strict_types = 1);



class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php

declare(strict_types = 1);



class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment

declare(strict_types = 1);



class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */

declare(ticks=1, strict_types = 1);



class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_5_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountAfterDeclare": 3}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php

declare(strict_types = 1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php


declare(strict_types = 1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php


declare(strict_types = 1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php


declare(strict_types = 1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment


declare(strict_types = 1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */


declare(ticks=1, strict_types = 1);
class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_6_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"linesCountBeforeDeclare": "2", "linesCountAfterDeclare": "x"}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php


declare(strict_types = 1) ;
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT,
        ),
        r#"<?php

declare(strict_types = 1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT_2,
        ),
        r#"<?php

declare(strict_types = 1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT_3,
        ),
        r#"<?php

declare(strict_types = 1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT_4,
        ),
        r#"<?php
// comment

declare(strict_types = 1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT_5,
        ),
        r#"<?php

/**
 * Header
 */

declare(ticks=1, strict_types = 1);

class A {}
"#
    );
}

#[test]
fn declare_strict_types_config_7_file_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"#,
            r#"{"declareOnFirstLine": false}"#,
            DECLARE_STRICT_TYPES_INPUT_6,
        ),
        r#"<?php

declare(strict_types = 1) ;
"#
    );
}

const USELESS_PARENTHESES_COMPLEX_TERNARY_INPUT: &str = r#"<?php
$a = ($b) ? 1 : 2;
$c = ($b && $d) ? 1 : 2;
$e = ($b
    || $d) ? 1 : 2;
$f = ($b
    + $d) ? 1 : 2;
$g = ($b or $d) ? 1 : 2;
$h = (new Foo())->bar();
$i = (new Foo)->bar();
$j = (new Foo())?->bar;
$k = (new Foo());
$l = [(new Foo()), (new Bar)];
foo((new Foo()), ($a));
$m = (new Foo())::class;
$n = ($a + $b) * 2;
"#;

#[test]
fn useless_parentheses_complex_ternary() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff"#,
            r#"{"ignoreComplexTernaryConditions": true}"#,
            USELESS_PARENTHESES_COMPLEX_TERNARY_INPUT,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$c = ($b && $d) ? 1 : 2;
$e = ($b
    || $d) ? 1 : 2;
$f = $b
    + $d ? 1 : 2;
$g = ($b or $d) ? 1 : 2;
$h = (new Foo())->bar();
$i = (new Foo)->bar();
$j = (new Foo())?->bar;
$k = new Foo();
$l = [new Foo(), new Bar];
foo(new Foo(), $a);
$m = (new Foo())::class;
$n = ($a + $b) * 2;
"#
    );
}

#[test]
fn useless_parentheses_around_new() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff"#,
            r#"{"enableCheckAroundNew": true}"#,
            USELESS_PARENTHESES_COMPLEX_TERNARY_INPUT,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$c = $b && $d ? 1 : 2;
$e = $b
    || $d ? 1 : 2;
$f = $b
    + $d ? 1 : 2;
$g = ($b or $d) ? 1 : 2;
$h = new Foo()->bar();
$i = (new Foo)->bar();
$j = new Foo()?->bar;
$k = new Foo();
$l = [new Foo(), new Bar];
foo(new Foo(), $a);
$m = (new Foo())::class;
$n = ($a + $b) * 2;
"#
    );
}

#[test]
fn useless_parentheses_both() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff"#,
            r#"{"ignoreComplexTernaryConditions": true, "enableCheckAroundNew": true}"#,
            USELESS_PARENTHESES_COMPLEX_TERNARY_INPUT,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$c = ($b && $d) ? 1 : 2;
$e = ($b
    || $d) ? 1 : 2;
$f = $b
    + $d ? 1 : 2;
$g = ($b or $d) ? 1 : 2;
$h = new Foo()->bar();
$i = (new Foo)->bar();
$j = new Foo()?->bar;
$k = new Foo();
$l = [new Foo(), new Bar];
foo(new Foo(), $a);
$m = (new Foo())::class;
$n = ($a + $b) * 2;
"#
    );
}

#[test]
fn useless_parentheses_neither() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\UselessParenthesesSniff"#,
            r#"{"ignoreComplexTernaryConditions": false, "enableCheckAroundNew": false}"#,
            USELESS_PARENTHESES_COMPLEX_TERNARY_INPUT,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$c = $b && $d ? 1 : 2;
$e = $b
    || $d ? 1 : 2;
$f = $b
    + $d ? 1 : 2;
$g = ($b or $d) ? 1 : 2;
$h = (new Foo())->bar();
$i = (new Foo)->bar();
$j = (new Foo())?->bar;
$k = new Foo();
$l = [new Foo(), new Bar];
foo(new Foo(), $a);
$m = (new Foo())::class;
$n = ($a + $b) * 2;
"#
    );
}

const EXPLICIT_ASSERTION_INTEGER_RANGES_INPUT: &str = r#"<?php
function f() {
    /** @var int<0, 5> $a */
    $a = g();
    /** @var int<min, 10> $b */
    $b = g();
    /** @var int<-3, max> $c */
    $c = g();
    /** @var positive-int $d */
    $d = g();
    /** @var non-positive-int|null $e */
    $e = g();
    /** @var literal-int $f */
    $f = g();
    /** @var non-empty-string $h */
    $h = g();
    /** @var numeric-string|int $i */
    $i = g();
    /** @var callable-string $j */
    $j = g();
    /** @var class-string $k */
    $k = g();
    /** @var non-falsy-string $l */
    $l = g();
    /** @var literal-string $m */
    $m = g();
    /** @var int<0x1, 0b11> $n */
    $n = g();
    /** @var int<a, 5> $o */
    $o = g();
    /** @var Foo|int<1, 2> $p */
    $p = g();
    /** @var lowercase-string&non-empty-string $q */
    $q = g();
    /** @var int $r */
    $r = g();
}
"#;

#[test]
fn explicit_assertion_integer_ranges() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff"#,
            r#"{"enableIntegerRanges": true}"#,
            EXPLICIT_ASSERTION_INTEGER_RANGES_INPUT,
        ),
        r#"<?php
function f() {
    $a = g();
	\assert(\is_int($a) && $a >= 0 && $a <= 5);
    $b = g();
	\assert(\is_int($b) && $b <= 10);
    $c = g();
	\assert(\is_int($c) && $c >= -3);
    $d = g();
	\assert(\is_int($d) && $d > 0);
    $e = g();
	\assert((\is_int($e) && $e < 0) || $e === null);
    $f = g();
	\assert(\is_int($f));
    /** @var non-empty-string $h */
    $h = g();
    /** @var numeric-string|int $i */
    $i = g();
    /** @var callable-string $j */
    $j = g();
    /** @var class-string $k */
    $k = g();
    /** @var non-falsy-string $l */
    $l = g();
    /** @var literal-string $m */
    $m = g();
    $n = g();
	\assert(\is_int($n) && $n >= 0x1 && $n <= 0b11);
    /** @var int<a, 5> $o */
    $o = g();
    $p = g();
	\assert($p instanceof Foo || (\is_int($p) && $p >= 1 && $p <= 2));
    /** @var lowercase-string&non-empty-string $q */
    $q = g();
    $r = g();
	\assert(\is_int($r));
}
"#
    );
}

#[test]
fn explicit_assertion_string_types() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff"#,
            r#"{"enableAdvancedStringTypes": true}"#,
            EXPLICIT_ASSERTION_INTEGER_RANGES_INPUT,
        ),
        r#"<?php
function f() {
    /** @var int<0, 5> $a */
    $a = g();
    /** @var int<min, 10> $b */
    $b = g();
    /** @var int<-3, max> $c */
    $c = g();
    /** @var positive-int $d */
    $d = g();
    /** @var non-positive-int|null $e */
    $e = g();
    /** @var literal-int $f */
    $f = g();
    $h = g();
	\assert(\is_string($h) && $h !== '');
    $i = g();
	\assert((\is_string($i) && \is_numeric($i)) || \is_int($i));
    $j = g();
	\assert(\is_string($j) && \is_callable($j));
    /** @var class-string $k */
    $k = g();
    $l = g();
	\assert(\is_string($l) && (bool) $l === true);
    $m = g();
	\assert(\is_string($m));
    /** @var int<0x1, 0b11> $n */
    $n = g();
    /** @var int<a, 5> $o */
    $o = g();
    /** @var Foo|int<1, 2> $p */
    $p = g();
    $q = g();
	\assert(\is_string($q) && \is_string($q) && $q !== '');
    $r = g();
	\assert(\is_int($r));
}
"#
    );
}

#[test]
fn explicit_assertion_both() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff"#,
            r#"{"enableIntegerRanges": true, "enableAdvancedStringTypes": true}"#,
            EXPLICIT_ASSERTION_INTEGER_RANGES_INPUT,
        ),
        r#"<?php
function f() {
    $a = g();
	\assert(\is_int($a) && $a >= 0 && $a <= 5);
    $b = g();
	\assert(\is_int($b) && $b <= 10);
    $c = g();
	\assert(\is_int($c) && $c >= -3);
    $d = g();
	\assert(\is_int($d) && $d > 0);
    $e = g();
	\assert((\is_int($e) && $e < 0) || $e === null);
    $f = g();
	\assert(\is_int($f));
    $h = g();
	\assert(\is_string($h) && $h !== '');
    $i = g();
	\assert((\is_string($i) && \is_numeric($i)) || \is_int($i));
    $j = g();
	\assert(\is_string($j) && \is_callable($j));
    /** @var class-string $k */
    $k = g();
    $l = g();
	\assert(\is_string($l) && (bool) $l === true);
    $m = g();
	\assert(\is_string($m));
    $n = g();
	\assert(\is_int($n) && $n >= 0x1 && $n <= 0b11);
    /** @var int<a, 5> $o */
    $o = g();
    $p = g();
	\assert($p instanceof Foo || (\is_int($p) && $p >= 1 && $p <= 2));
    $q = g();
	\assert(\is_string($q) && \is_string($q) && $q !== '');
    $r = g();
	\assert(\is_int($r));
}
"#
    );
}

#[test]
fn explicit_assertion_neither() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\PHP\RequireExplicitAssertionSniff"#,
            r#"{"enableIntegerRanges": false, "enableAdvancedStringTypes": false}"#,
            EXPLICIT_ASSERTION_INTEGER_RANGES_INPUT,
        ),
        r#"<?php
function f() {
    /** @var int<0, 5> $a */
    $a = g();
    /** @var int<min, 10> $b */
    $b = g();
    /** @var int<-3, max> $c */
    $c = g();
    /** @var positive-int $d */
    $d = g();
    /** @var non-positive-int|null $e */
    $e = g();
    /** @var literal-int $f */
    $f = g();
    /** @var non-empty-string $h */
    $h = g();
    /** @var numeric-string|int $i */
    $i = g();
    /** @var callable-string $j */
    $j = g();
    /** @var class-string $k */
    $k = g();
    /** @var non-falsy-string $l */
    $l = g();
    /** @var literal-string $m */
    $m = g();
    /** @var int<0x1, 0b11> $n */
    $n = g();
    /** @var int<a, 5> $o */
    $o = g();
    /** @var Foo|int<1, 2> $p */
    $p = g();
    /** @var lowercase-string&non-empty-string $q */
    $q = g();
    $r = g();
	\assert(\is_int($r));
}
"#
    );
}

const ARRAY_TYPE_HINT_TRAVERSABLE_INPUT: &str = r#"<?php
namespace App;

use Doctrine\Common\Collections\Collection;
use Other\Bag as MyBag;

class A
{
    /**
     * @param Foo[]|Collection $a
     * @param MyBag|Bar[] $b
     * @param Foo[]|\Traversable $c
     * @param Foo[]|iterable $d
     * @param Foo[]|Local $e
     * @param Foo[][] $f
     * @return Foo[]|\ArrayObject
     */
    public function b($a, $b, $c, $d, $e, $f) {}
}
"#;

#[test]
fn array_type_hint_traversable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DisallowArrayTypeHintSyntaxSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Common\\Collections\\Collection", "\\Other\\Bag", "Traversable"]}"#,
            ARRAY_TYPE_HINT_TRAVERSABLE_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Common\Collections\Collection;
use Other\Bag as MyBag;

class A
{
    /**
	 * @param Collection<Foo> $a
	 * @param MyBag<Bar> $b
	 * @param Foo[]|\Traversable $c
	 * @param Foo[]|iterable $d
	 * @param Foo[]|Local $e
	 * @param Foo[][] $f
	 * @return Foo[]|\ArrayObject
	 */
    public function b($a, $b, $c, $d, $e, $f) {}
}
"#
    );
}

#[test]
fn array_type_hint_traversable_local() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DisallowArrayTypeHintSyntaxSniff"#,
            r#"{"traversableTypeHints": ["App\\Local", " \\ArrayObject "]}"#,
            ARRAY_TYPE_HINT_TRAVERSABLE_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Common\Collections\Collection;
use Other\Bag as MyBag;

class A
{
    /**
	 * @param array<Foo>|Collection $a
	 * @param MyBag|array<Bar> $b
	 * @param Foo[]|\Traversable $c
	 * @param Foo[]|iterable $d
	 * @param Foo[]|Local $e
	 * @param Foo[][] $f
	 * @return Foo[]|\ArrayObject
	 */
    public function b($a, $b, $c, $d, $e, $f) {}
}
"#
    );
}

#[test]
fn array_type_hint_traversable_empty() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\DisallowArrayTypeHintSyntaxSniff"#,
            r#"{"traversableTypeHints": []}"#,
            ARRAY_TYPE_HINT_TRAVERSABLE_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Common\Collections\Collection;
use Other\Bag as MyBag;

class A
{
    /**
	 * @param array<Foo>|Collection $a
	 * @param MyBag|array<Bar> $b
	 * @param Foo[]|\Traversable $c
	 * @param Foo[]|iterable $d
	 * @param Foo[]|Local $e
	 * @param Foo[][] $f
	 * @return Foo[]|\ArrayObject
	 */
    public function b($a, $b, $c, $d, $e, $f) {}
}
"#
    );
}

const SINGLE_LINE_CALL_MAX_INPUT: &str = r#"<?php
function f() {
    foo(
        $a,
        $b
    );
    foo(
        $a,
        bar($b)
    );
    foo(
        $a,
        [1, 2],
        fn () => 1
    );
    foo(
        'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc'
    );
    $x->method(
        $a, // comment
        $b
    );
    return new Foo(
        $a,
        function () { return 1; }
    );
}
"#;

#[test]
fn single_line_call_max_40() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"#,
            r#"{"maxLineLength": 40}"#,
            SINGLE_LINE_CALL_MAX_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo(
        $a,
        bar($b)
    );
    foo(
        $a,
        [1, 2],
        fn () => 1
    );
    foo(
        'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc'
    );
    $x->method(
        $a, // comment
        $b
    );
    return new Foo(
        $a,
        function () { return 1; }
    );
}
"#
    );
}

#[test]
fn single_line_call_max_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"#,
            r#"{"maxLineLength": 0}"#,
            SINGLE_LINE_CALL_MAX_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo(
        $a,
        bar($b)
    );
    foo(
        $a,
        [1, 2],
        fn () => 1
    );
    foo('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc');
    $x->method(
        $a, // comment
        $b
    );
    return new Foo(
        $a,
        function () { return 1; }
    );
}
"#
    );
}

#[test]
fn single_line_call_complex() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"#,
            r#"{"ignoreWithComplexParameter": false}"#,
            SINGLE_LINE_CALL_MAX_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo($a, bar($b));
    foo($a, [1, 2], fn () => 1);
    foo(
        'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
        'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
        'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc'
    );
    $x->method(
        $a, // comment
        $b
    );
    return new Foo($a, function () { return 1; });
}
"#
    );
}

#[test]
fn single_line_call_complex_unlimited() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"#,
            r#"{"ignoreWithComplexParameter": false, "maxLineLength": 0}"#,
            SINGLE_LINE_CALL_MAX_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo($a, bar($b));
    foo($a, [1, 2], fn () => 1);
    foo('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc');
    $x->method(
        $a, // comment
        $b
    );
    return new Foo($a, function () { return 1; });
}
"#
    );
}

#[test]
fn single_line_call_simple_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireSingleLineCallSniff"#,
            r#"{"ignoreWithComplexParameter": true, "maxLineLength": 200}"#,
            SINGLE_LINE_CALL_MAX_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo(
        $a,
        bar($b)
    );
    foo(
        $a,
        [1, 2],
        fn () => 1
    );
    foo('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccccccccccccccccccccccccccccccccccccccc');
    $x->method(
        $a, // comment
        $b
    );
    return new Foo(
        $a,
        function () { return 1; }
    );
}
"#
    );
}

const MULTI_LINE_CALL_MIN_LENGTH_INPUT: &str = r#"<?php
function f() {
    foo($a, $b);
    foo($a);
    $x->method($a, $b, $c);
    Foo::create($aaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $ccccccccccccccccccccccccccccccccc, $dddddddddddddddddddddddddd);
    sprintf('%s %s', $a, $b);
    \printf('%s %s %s', $a, $b, $c);
    $this->assertSame($aaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $ccccccccccccccccccccccccccccccccc, $ddddddddddddd);
    new Foo($a, $b);
    bar();
}
"#;

#[test]
fn multi_line_call_min_length_30() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": 30}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo($a);
    $x->method($a, $b, $c);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf('%s %s', $a, $b);
    \printf(
		'%s %s %s',
		$a,
		$b,
		$c
	);
    $this->assertSame(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$ddddddddddddd
	);
    new Foo($a, $b);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_min_length_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": 0}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo(
		$a,
		$b
	);
    foo(
		$a
	);
    $x->method(
		$a,
		$b,
		$c
	);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf(
		'%s %s',
		$a,
		$b
	);
    \printf(
		'%s %s %s',
		$a,
		$b,
		$c
	);
    $this->assertSame(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$ddddddddddddd
	);
    new Foo(
		$a,
		$b
	);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_min_parameters_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minParametersCount": 3}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo($a);
    $x->method(
		$a,
		$b,
		$c
	);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf(
		'%s %s',
		$a,
		$b
	);
    \printf(
		'%s %s %s',
		$a,
		$b,
		$c
	);
    $this->assertSame(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$ddddddddddddd
	);
    new Foo($a, $b);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_min_parameters_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minParametersCount": 2}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo(
		$a,
		$b
	);
    foo($a);
    $x->method(
		$a,
		$b,
		$c
	);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf(
		'%s %s',
		$a,
		$b
	);
    \printf(
		'%s %s %s',
		$a,
		$b,
		$c
	);
    $this->assertSame(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$ddddddddddddd
	);
    new Foo(
		$a,
		$b
	);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_both_is_invalid() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": 30, "minParametersCount": 2}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        MULTI_LINE_CALL_MIN_LENGTH_INPUT
    );
}

#[test]
fn multi_line_call_excluded() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": 0, "excludedCallPatterns": ["/^s?printf$/", "~^assert~i", "/create/"]}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo(
		$a,
		$b
	);
    foo(
		$a
	);
    $x->method(
		$a,
		$b,
		$c
	);
    Foo::create($aaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $ccccccccccccccccccccccccccccccccc, $dddddddddddddddddddddddddd);
    sprintf('%s %s', $a, $b);
    \printf('%s %s %s', $a, $b, $c);
    $this->assertSame($aaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $ccccccccccccccccccccccccccccccccc, $ddddddddddddd);
    new Foo(
		$a,
		$b
	);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_excluded_default_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"excludedCallPatterns": ["/assertSame/"]}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo($a, $b);
    foo($a);
    $x->method($a, $b, $c);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf('%s %s', $a, $b);
    \printf('%s %s %s', $a, $b, $c);
    $this->assertSame($aaaaaaaaaaaaaaaaaaaaaaaaaaa, $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, $ccccccccccccccccccccccccccccccccc, $ddddddddddddd);
    new Foo($a, $b);
    bar();
}
"#
    );
}

#[test]
fn multi_line_call_invalid_pattern() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": 0, "excludedCallPatterns": ["/a/x"]}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        MULTI_LINE_CALL_MIN_LENGTH_INPUT
    );
}

#[test]
fn multi_line_call_null_options() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Functions\RequireMultiLineCallSniff"#,
            r#"{"minLineLength": null, "minParametersCount": 2}"#,
            MULTI_LINE_CALL_MIN_LENGTH_INPUT,
        ),
        r#"<?php
function f() {
    foo(
		$a,
		$b
	);
    foo($a);
    $x->method(
		$a,
		$b,
		$c
	);
    Foo::create(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$dddddddddddddddddddddddddd
	);
    sprintf(
		'%s %s',
		$a,
		$b
	);
    \printf(
		'%s %s %s',
		$a,
		$b,
		$c
	);
    $this->assertSame(
		$aaaaaaaaaaaaaaaaaaaaaaaaaaa,
		$bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
		$ccccccccccccccccccccccccccccccccc,
		$ddddddddddddd
	);
    new Foo(
		$a,
		$b
	);
    bar();
}
"#
    );
}

const REFERENCE_USED_NAMES_INPUT: &str = r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;

class Thing2 extends \Foo\Bar implements \Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(\Foo\Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = \strlen('a') + \Foo\helper() + strlen('b') + count([]);
            echo \PHP_EOL, \Foo\SOME_CONST, PHP_EOL, E_ALL;
            new \Vendor\Lib\Deep\Thing3();
            new \Other\Imported();
            new \DateTimeImmutable();
        } catch (\Foo\MyException | \Throwable | \TypeError $e) {
        } catch (\Foo\SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[\Foo\Attr(\Foo\Attr::X)]
function withAttribute() {}
"#;

#[test]
fn reference_used_names_config_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;
use Foo\Doc\Param;
use Foo\Doc\Ret;
use Foo\Doc\SomeException;
use Foo\Doc\Consts;

class Thing2 extends Bar implements Countable
{
    /**
	 * @param \Foo\Doc\Param $a
	 * @return \Foo\Doc\Ret|null
	 * @throws SomeException
	 * @var Consts::NAME
	 */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

const REFERENCE_USED_NAMES_INPUT_2: &str = r#"<?php
use Foo\Imported;

/** @var \DateTime $a */
$a = new \DateTime();
$b = new \Foo\Bar();
$c = \strlen('a') . \PHP_EOL;
$d = new Foo\Qux();
try {} catch (\Exception $e) {}
"#;

#[test]
fn reference_used_names_config_0_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedExceptions": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (\Foo\MyException | \Throwable | \TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_1_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedExceptions": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (\Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedExceptions": true, "specialExceptionNames": ["Foo\\SpecialThing"], "ignoredNames": ["Foo\\MyException", "Throwable"]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | \TypeError $e) {
        } catch (\Foo\SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_2_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedExceptions": true, "specialExceptionNames": ["Foo\\SpecialThing"], "ignoredNames": ["Foo\\MyException", "Throwable"]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (\Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedGlobalClasses": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use Foo\MyException;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements \Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new \DateTimeImmutable();
        } catch (MyException | \Throwable | \TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_3_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedGlobalClasses": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedGlobalFunctions": true, "allowFullyQualifiedGlobalConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function Foo\helper;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = \strlen('a') + helper() + strlen('b') + count([]);
            echo \PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_4_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedGlobalFunctions": true, "allowFullyQualifiedGlobalConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_5() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalFunctions": false}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use function count;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_5_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalFunctions": false}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_6() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalConstants": false}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use const E_ALL;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_6_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalConstants": false}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_7() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalFunctions": false, "allowFallbackGlobalConstants": false, "allowFullyQualifiedGlobalFunctions": true, "allowFullyQualifiedGlobalConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function Foo\helper;
use function strlen;
use function count;
use const Foo\SOME_CONST;
use const PHP_EOL;
use const E_ALL;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = \strlen('a') + helper() + strlen('b') + count([]);
            echo \PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_7_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFallbackGlobalFunctions": false, "allowFallbackGlobalConstants": false, "allowFullyQualifiedGlobalFunctions": true, "allowFullyQualifiedGlobalConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_8() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowWhenNoNamespace": false}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_8_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowWhenNoNamespace": false}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        REFERENCE_USED_NAMES_INPUT_2
    );
}

#[test]
fn reference_used_names_config_9() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowPartialUses": false}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_9_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowPartialUses": false}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_10() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingClasses": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_10_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingClasses": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_11() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingFunctions": true, "allowFullyQualifiedNameForCollidingConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_11_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingFunctions": true, "allowFullyQualifiedNameForCollidingConstants": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_12() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": ["Foo"]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Foo\Baz;
use function Foo\helper;
use const Foo\SOME_CONST;
use Foo\MyException;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements \Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = \strlen('a') + helper() + strlen('b') + count([]);
            echo \PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new \Vendor\Lib\Deep\Thing3();
            new \Other\Imported();
            new \DateTimeImmutable();
        } catch (MyException | \Throwable | \TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_12_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": ["Foo"]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new \DateTime();
$b = new Bar();
$c = \strlen('a') . \PHP_EOL;
$d = new Qux();
try {} catch (\Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_13() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": ["Vendor\\Lib", "Other"]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Vendor\Lib\Deep\Thing3;

class Thing2 extends \Foo\Bar implements \Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(\Foo\Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = \strlen('a') + \Foo\helper() + strlen('b') + count([]);
            echo \PHP_EOL, \Foo\SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new \DateTimeImmutable();
        } catch (\Foo\MyException | \Throwable | \TypeError $e) {
        } catch (\Foo\SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[\Foo\Attr(\Foo\Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_13_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": ["Vendor\\Lib", "Other"]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        REFERENCE_USED_NAMES_INPUT_2
    );
}

#[test]
fn reference_used_names_config_14() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": []}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_14_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": []}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_15() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": [""]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        REFERENCE_USED_NAMES_INPUT
    );
}

#[test]
fn reference_used_names_config_15_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUse": [""]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        REFERENCE_USED_NAMES_INPUT_2
    );
}

#[test]
fn reference_used_names_config_16() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Vendor\\Lib"]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Lib\Deep\Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_16_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Vendor\\Lib"]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_17() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Vendor\\Lib as VL", "\\Foo\\Doc AS  Docs"], "searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib as VL;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;
use Foo\Doc as Docs;

class Thing2 extends Bar implements Countable
{
    /**
	 * @param Docs\Param $a
	 * @return \Foo\Doc\Ret|null
	 * @throws Docs\SomeException
	 * @var Docs\Consts::NAME
	 */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new VL\Deep\Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_17_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Vendor\\Lib as VL", "\\Foo\\Doc AS  Docs"], "searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_18() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Foo\\Doc"], "namespacesRequiredToUse": ["Nothing"], "searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        REFERENCE_USED_NAMES_INPUT
    );
}

#[test]
fn reference_used_names_config_18_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesRequiredToUsePartially": ["Foo\\Doc"], "namespacesRequiredToUse": ["Nothing"], "searchAnnotations": true}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        REFERENCE_USED_NAMES_INPUT_2
    );
}

#[test]
fn reference_used_names_config_19() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesAllowedToUsePartially": ["Foo"]}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Countable;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use DateTimeImmutable;
use Foo\MyException;
use Throwable;
use TypeError;
use Foo\SpecialThing;
use Foo\Attr;

class Thing2 extends Bar implements Countable
{
    /**
     * @param \Foo\Doc\Param $a
     * @return \Foo\Doc\Ret|null
     * @throws \Foo\Doc\SomeException
     * @var \Foo\Doc\Consts::NAME
     */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new DateTimeImmutable();
        } catch (MyException | Throwable | TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_19_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"namespacesAllowedToUsePartially": ["Foo"]}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var \DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

#[test]
fn reference_used_names_config_20() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"searchAnnotations": true, "allowFullyQualifiedGlobalClasses": true, "allowFallbackGlobalFunctions": false}"#,
            REFERENCE_USED_NAMES_INPUT,
        ),
        r#"<?php
namespace App;

use Foo\Imported;
use Foo\Partial;
use Vendor\Colliding as Thing;
use Foo\Bar;
use Foo\Baz;
use function strlen;
use function Foo\helper;
use function count;
use const PHP_EOL;
use const Foo\SOME_CONST;
use Vendor\Lib\Deep\Thing3;
use Foo\MyException;
use Foo\SpecialThing;
use Foo\Attr;
use Foo\Doc\Param;
use Foo\Doc\Ret;
use Foo\Doc\SomeException;
use Foo\Doc\Consts;

class Thing2 extends Bar implements \Countable
{
    /**
	 * @param \Foo\Doc\Param $a
	 * @return \Foo\Doc\Ret|null
	 * @throws SomeException
	 * @var Consts::NAME
	 */
    public function a(Baz $a, Partial\Sub $b): \Other\Thing
    {
        try {
            $x = strlen('a') + helper() + strlen('b') + count([]);
            echo PHP_EOL, SOME_CONST, PHP_EOL, E_ALL;
            new Thing3();
            new \Other\Imported();
            new \DateTimeImmutable();
        } catch (MyException | \Throwable | \TypeError $e) {
        } catch (SpecialThing $e) {
        }
        return new \Other\Thing();
    }
}

function strlen2() {}
#[Attr(Attr::X)]
function withAttribute() {}
"#
    );
}

#[test]
fn reference_used_names_config_20_no_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"searchAnnotations": true, "allowFullyQualifiedGlobalClasses": true, "allowFallbackGlobalFunctions": false}"#,
            REFERENCE_USED_NAMES_INPUT_2,
        ),
        r#"<?php
use Foo\Imported;
use Foo\Bar;
use Foo\Qux;

/** @var DateTime $a */
$a = new DateTime();
$b = new Bar();
$c = strlen('a') . PHP_EOL;
$d = new Qux();
try {} catch (Exception $e) {}
"#
    );
}

const REFERENCE_USED_NAMES_COLLIDING_INPUT: &str = r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, \trim('a'), \E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new \stdClass();
"#;

#[test]
fn reference_used_names_colliding_0() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingClasses": true}"#,
            REFERENCE_USED_NAMES_COLLIDING_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;
use function trim;
use const E_ERROR;
use stdClass;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, trim('a'), E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new stdClass();
"#
    );
}

#[test]
fn reference_used_names_colliding_1() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingFunctions": true}"#,
            REFERENCE_USED_NAMES_COLLIDING_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;
use function trim;
use const E_ERROR;
use stdClass;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, trim('a'), E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new stdClass();
"#
    );
}

#[test]
fn reference_used_names_colliding_2() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingConstants": true}"#,
            REFERENCE_USED_NAMES_COLLIDING_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;
use function trim;
use const E_ERROR;
use stdClass;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, trim('a'), E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new stdClass();
"#
    );
}

#[test]
fn reference_used_names_colliding_3() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingClasses": false, "allowFullyQualifiedNameForCollidingFunctions": false}"#,
            REFERENCE_USED_NAMES_COLLIDING_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;
use function trim;
use const E_ERROR;
use stdClass;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, trim('a'), E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new stdClass();
"#
    );
}

#[test]
fn reference_used_names_colliding_4() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Namespaces\ReferenceUsedNamesOnlySniff"#,
            r#"{"allowFullyQualifiedNameForCollidingClasses": true, "allowFullyQualifiedNameForCollidingFunctions": true, "allowFullyQualifiedNameForCollidingConstants": true, "allowFullyQualifiedGlobalClasses": true}"#,
            REFERENCE_USED_NAMES_COLLIDING_INPUT,
        ),
        r#"<?php
namespace App;

use function Foo\strlen;
use const Foo\PHP_EOL;
use Foo\DateTime;
use function trim;
use const E_ERROR;

function count() {}
const E_ALL = 1;
class Exception {}

echo \strlen('a'), \count([]), \PHP_EOL, \E_ALL, trim('a'), E_ERROR;
new \DateTime();
new \Exception();
new \Bar\Baz();
new Baz();
new \Qux\Baz();
new \stdClass();
"#
    );
}

const PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT: &str = r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#;

#[test]
fn parameter_type_hint_enable_object_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param string[]|Collection $f
     */
    public function params($a, mixed $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_static_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableStaticTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_mixed_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableMixedTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param mixed $b
     * @param string[]|Collection $f
     */
    public function params(object $a, $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_union_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param int|string $c
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, $c, Foo&Bar $d, null $e, $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_intersection_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableIntersectionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param Foo&Bar $d
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, int|string $c, $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_never_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableNeverTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_standalone_null_true_false_type_hints_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableStandaloneNullTrueFalseTypeHints": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param null $e
     * @param string[]|Collection $f
     * @param false $h
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, $e, array|Collection $f, Collection $g, bool $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_enable_native_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_all_true() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableObjectTypeHint": true, "enableStaticTypeHint": true, "enableMixedTypeHint": true, "enableUnionTypeHint": true, "enableIntersectionTypeHint": true, "enableNeverTypeHint": true, "enableStandaloneNullTrueFalseTypeHints": true, "enableNativeTypeHint": true}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param string[]|Collection $f
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, null $e, array|Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_all_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false, "enableStaticTypeHint": false, "enableMixedTypeHint": false, "enableUnionTypeHint": false, "enableIntersectionTypeHint": false, "enableNeverTypeHint": false, "enableStandaloneNullTrueFalseTypeHints": false, "enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param false $h
     */
    public function params($a, $b, $c, $d, $e, $f, Collection $g, bool $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_traversable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Collection", "\\Traversable"]}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param string[]|Collection $f
     * @param Collection $g
     */
    public function params(object $a, mixed $b, int|string $c, Foo&Bar $d, null $e, Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn parameter_type_hint_traversable_no_union() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"#,
            r#"{"traversableTypeHints": [" \\Doctrine\\Collection ", ""], "enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param int|string $c
     * @param string[]|Collection $f
     * @param Collection $g
     */
    public function params(object $a, mixed $b, $c, Foo&Bar $d, null $e, Collection $f, Collection $g, false $h, int $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_object_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_static_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableStaticTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_mixed_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableMixedTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    /** @var mixed */
    private $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_union_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    /** @var int|string */
    private $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    /** @var false|int */
    private $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_intersection_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableIntersectionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    /** @var Foo&Bar */
    private $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_never_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableNeverTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_standalone_null_true_false_type_hints_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableStandaloneNullTrueFalseTypeHints": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private bool $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_enable_native_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT
    );
}

#[test]
fn property_type_hint_all_true() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableObjectTypeHint": true, "enableStaticTypeHint": true, "enableMixedTypeHint": true, "enableUnionTypeHint": true, "enableIntersectionTypeHint": true, "enableNeverTypeHint": true, "enableStandaloneNullTrueFalseTypeHints": true, "enableNativeTypeHint": true}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private array|Collection $collection;
    private Collection $bare;
    /** @var string[]|\Traversable */
    private array|\Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_all_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false, "enableStaticTypeHint": false, "enableMixedTypeHint": false, "enableUnionTypeHint": false, "enableIntersectionTypeHint": false, "enableNeverTypeHint": false, "enableStandaloneNullTrueFalseTypeHints": false, "enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT
    );
}

#[test]
fn property_type_hint_traversable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Collection", "\\Traversable"]}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    private int|string $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    private false|int $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private Collection $collection;
    /** @var Collection */
    private Collection $bare;
    /** @var string[]|\Traversable */
    private \Traversable $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn property_type_hint_traversable_no_union() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"#,
            r#"{"traversableTypeHints": [" \\Doctrine\\Collection ", ""], "enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    private object $object;
    private mixed $mixed;
    /** @var int|string */
    private $union;
    private Foo&Bar $intersection;
    private null $null;
    private true $true;
    /** @var false|int */
    private $falseOrInt;
    private int $int;
    /** @var string[]|Collection */
    private Collection $collection;
    /** @var Collection */
    private Collection $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j) {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue() { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever() { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** @return int */
    public function retInt() { return 1; }
    public function retVoid() { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_object_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_static_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableStaticTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_mixed_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableMixedTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_union_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_intersection_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableIntersectionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_never_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableNeverTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** @return never */
    public function retNever(): void { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_standalone_null_true_false_type_hints_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableStandaloneNullTrueFalseTypeHints": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue(): bool { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_enable_native_type_hint_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_all_true() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableObjectTypeHint": true, "enableStaticTypeHint": true, "enableMixedTypeHint": true, "enableUnionTypeHint": true, "enableIntersectionTypeHint": true, "enableNeverTypeHint": true, "enableStandaloneNullTrueFalseTypeHints": true, "enableNativeTypeHint": true}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): array|Collection { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_all_false() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"enableObjectTypeHint": false, "enableStaticTypeHint": false, "enableMixedTypeHint": false, "enableUnionTypeHint": false, "enableIntersectionTypeHint": false, "enableNeverTypeHint": false, "enableStandaloneNullTrueFalseTypeHints": false, "enableNativeTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** @return object */
    public function retObject() { return $this->object; }
    /** @return mixed */
    public function retMixed() { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** @return Foo&Bar */
    public function retIntersection() { return $this->intersection; }
    /** @return null */
    public function retNull() { return null; }
    /** @return true */
    public function retTrue(): bool { return true; }
    /** @return static */
    public function retStatic() { return $this; }
    /** @return never */
    public function retNever(): void { throw new \Exception(); }
    /** @return never */
    public function retNeverVoid(): void { throw new \Exception(); }
    /** @return true */
    public function retTrueBool(): bool { return true; }
    /** @return string[]|Collection */
    public function retCollection() { return $this->collection; }
    /** */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_traversable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Collection", "\\Traversable"]}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** */
    public function retUnion(): int|string { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): Collection { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

#[test]
fn return_type_hint_traversable_no_union() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"#,
            r#"{"traversableTypeHints": [" \\Doctrine\\Collection ", ""], "enableUnionTypeHint": false}"#,
            PARAMETER_TYPE_HINT_ENABLE_OBJECT_TYPE_HINT_INPUT,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

abstract class A
{
    /** @var object */
    private $object;
    /** @var mixed */
    private $mixed;
    /** @var int|string */
    private $union;
    /** @var Foo&Bar */
    private $intersection;
    /** @var null */
    private $null;
    /** @var true */
    private $true;
    /** @var false|int */
    private $falseOrInt;
    /** @var int */
    private $int;
    /** @var string[]|Collection */
    private $collection;
    /** @var Collection */
    private $bare;
    /** @var string[]|\Traversable */
    private $traversable;
    /** @var static */
    private $static;
    private $nothing;

    /**
     * @param object $a
     * @param mixed $b
     * @param int|string $c
     * @param Foo&Bar $d
     * @param null $e
     * @param string[]|Collection $f
     * @param Collection $g
     * @param false $h
     * @param int $i
     */
    public function params($a, $b, $c, $d, $e, $f, $g, $h, $i, $j): void {}

    /** */
    public function retObject(): object { return $this->object; }
    /** */
    public function retMixed(): mixed { return $this->mixed; }
    /** @return int|string */
    public function retUnion() { return $this->union; }
    /** */
    public function retIntersection(): Foo&Bar { return $this->intersection; }
    /** */
    public function retNull(): null { return null; }
    /** */
    public function retTrue(): true { return true; }
    /** @return static */
    public function retStatic(): static { return $this; }
    /** */
    public function retNever(): never { throw new \Exception(); }
    /** */
    public function retNeverVoid(): never { throw new \Exception(); }
    /** */
    public function retTrueBool(): true { return true; }
    /** @return string[]|Collection */
    public function retCollection(): Collection { return $this->collection; }
    /** @return Collection */
    public function retBare(): Collection { return $this->bare; }
    /** */
    public function retInt(): int { return 1; }
    public function retVoid(): void { }
    public function retValue() { return 1; }
}
"#
    );
}

const CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT: &str = r#"<?php
class A
{
    const A = 1;
    private const B = 'b';
    protected const C = 1.5, D = 2;
    public const E = [1];
    /** @var int */
    private const F = -1;
    /** @var string */
    const G = 'g';
    final private const H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const K = null;
}
"#;

#[test]
fn class_constant_type_hint_no_native() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"enableNativeTypeHint": false}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const A = 1;
    private const B = 'b';
    protected const C = 1.5, D = 2;
    public const E = [1];
    private const F = -1;
    const G = 'g';
    final private const H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_native() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"enableNativeTypeHint": true}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const int A = 1;
    private const string B = 'b';
    protected const float C = 1.5, D = 2;
    public const array E = [1];
    private const int F = -1;
    const string G = 'g';
    final private const true H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const null K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_fixable_no() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"fixableNativeTypeHint": "no"}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const A = 1;
    private const B = 'b';
    protected const C = 1.5, D = 2;
    public const E = [1];
    private const F = -1;
    const G = 'g';
    final private const H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_fixable_private() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"fixableNativeTypeHint": "private"}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const A = 1;
    private const string B = 'b';
    protected const C = 1.5, D = 2;
    public const E = [1];
    private const int F = -1;
    const G = 'g';
    final private const true H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_fixable_yes() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"fixableNativeTypeHint": "yes"}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const int A = 1;
    private const string B = 'b';
    protected const float C = 1.5, D = 2;
    public const array E = [1];
    private const int F = -1;
    const string G = 'g';
    final private const true H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const null K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_fixable_empty() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"fixableNativeTypeHint": ""}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const int A = 1;
    private const string B = 'b';
    protected const float C = 1.5, D = 2;
    public const array E = [1];
    private const int F = -1;
    const string G = 'g';
    final private const true H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const null K = null;
}
"#
    );
}

#[test]
fn class_constant_type_hint_fixable_other() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"#,
            r#"{"fixableNativeTypeHint": "maybe", "enableNativeTypeHint": true}"#,
            CLASS_CONSTANT_TYPE_HINT_NO_NATIVE_INPUT,
        ),
        r#"<?php
class A
{
    const int A = 1;
    private const string B = 'b';
    protected const float C = 1.5, D = 2;
    public const array E = [1];
    private const int F = -1;
    const string G = 'g';
    final private const true H = true;
    const int I = 1;
    const J = self::A;
}
interface I
{
    const null K = null;
}
"#
    );
}

const LINE_LENGTH_INPUT: &str = r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [
            1,
            2,
        ];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call(
            $firstArgument,
            $secondArgument
        );
        return $this->someLongMethodName($firstArgument, $secondArgument, $thirdArgument, $fourthArgument, $firstArgument, $secondArgument);
    }
}
"#;

#[test]
fn line_length_config_0() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 60}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run(
        $firstArgument,
        $secondArgument,
        $thirdArgument,
        $fourthArgument
    )
    {
        $short = [1, 2,];
        $array = [
            'first item of it',
            'second item of it',
            'third item of it',
            'fourth item of it',
            'fifth one'
        ];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_1() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 200}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [1, 2,];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName($firstArgument, $secondArgument, $thirdArgument, $fourthArgument, $firstArgument, $secondArgument);
    }
}
"#
    );
}

#[test]
fn line_length_config_2() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 100, "break_long_lines": false}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [1, 2,];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName($firstArgument, $secondArgument, $thirdArgument, $fourthArgument, $firstArgument, $secondArgument);
    }
}
"#
    );
}

#[test]
fn line_length_config_3() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 100, "inline_short_lines": false}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [
            1,
            2,
        ];
        $array = [
            'first item of it',
            'second item of it',
            'third item of it',
            'fourth item of it',
            'fifth one'
        ];
        $this->call(
            $firstArgument,
            $secondArgument
        );
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_4() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"break_long_lines": false, "inline_short_lines": false}"#,
            LINE_LENGTH_INPUT,
        ),
        LINE_LENGTH_INPUT
    );
}

#[test]
fn line_length_config_5() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"break_long_lines": false}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [1, 2,];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName($firstArgument, $secondArgument, $thirdArgument, $fourthArgument, $firstArgument, $secondArgument);
    }
}
"#
    );
}

#[test]
fn line_length_config_6() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"inline_short_lines": false}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [
            1,
            2,
        ];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call(
            $firstArgument,
            $secondArgument
        );
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_7() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 0}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run(
        $firstArgument,
        $secondArgument,
        $thirdArgument,
        $fourthArgument
    )
    {
        $short = [
            1,
            2,
        ];
        $array = [
            'first item of it',
            'second item of it',
            'third item of it',
            'fourth item of it',
            'fifth one'
        ];
        $this->call(
            $firstArgument,
            $secondArgument
        );
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_8() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 80.7}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run(
        $firstArgument,
        $secondArgument,
        $thirdArgument,
        $fourthArgument
    )
    {
        $short = [1, 2,];
        $array = [
            'first item of it',
            'second item of it',
            'third item of it',
            'fourth item of it',
            'fifth one'
        ];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_9() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": "80"}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run($firstArgument, $secondArgument, $thirdArgument, $fourthArgument)
    {
        $short = [1, 2,];
        $array = ['first item of it', 'second item of it', 'third item of it', 'fourth item of it', 'fifth one'];
        $this->call($firstArgument, $secondArgument);
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

#[test]
fn line_length_config_10() {
    assert_eq!(
        fix(
            r#"Symplify\CodingStandard\Fixer\LineLength\LineLengthFixer"#,
            r#"{"line_length": 40, "break_long_lines": true, "inline_short_lines": true}"#,
            LINE_LENGTH_INPUT,
        ),
        r#"<?php

class SomeClass
{
    public function run(
        $firstArgument,
        $secondArgument,
        $thirdArgument,
        $fourthArgument
    )
    {
        $short = [1, 2,];
        $array = [
            'first item of it',
            'second item of it',
            'third item of it',
            'fourth item of it',
            'fifth one'
        ];
        $this->call(
            $firstArgument,
            $secondArgument
        );
        return $this->someLongMethodName(
            $firstArgument,
            $secondArgument,
            $thirdArgument,
            $fourthArgument,
            $firstArgument,
            $secondArgument
        );
    }
}
"#
    );
}

const ARRAY_INDENT_INPUT: &str = r#"<?php
$a = [
  1,
        2,
    'k' => [
     3,
            4,
        ],
  ];
function f() {
    return array(
    'a' => 1,
        'b' => 2,
            );
}
$b = [1,
2];
"#;

#[test]
fn array_indent_config_0() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 2}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
  1,
  2,
  'k' => [
    3,
    4,
  ],
];
function f() {
    return array(
      'a' => 1,
      'b' => 2,
    );
}
$b = [1,
  2
];
"#
    );
}

#[test]
fn array_indent_config_1() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 8}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
        1,
        2,
        'k' => [
                3,
                4,
        ],
];
function f() {
    return array(
            'a' => 1,
            'b' => 2,
    );
}
$b = [1,
        2
];
"#
    );
}

#[test]
fn array_indent_config_2() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 0}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
1,
2,
'k' => [
3,
4,
],
];
function f() {
    return array(
    'a' => 1,
    'b' => 2,
    );
}
$b = [1,
2
];
"#
    );
}

#[test]
fn array_indent_config_3() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 4}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
    'k' => [
        3,
        4,
    ],
];
function f() {
    return array(
        'a' => 1,
        'b' => 2,
    );
}
$b = [1,
    2
];
"#
    );
}

#[test]
fn array_indent_config_4() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": "2"}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
    'k' => [
        3,
        4,
    ],
];
function f() {
    return array(
        'a' => 1,
        'b' => 2,
    );
}
$b = [1,
    2
];
"#
    );
}

#[test]
fn array_indent_config_5() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 3.9}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
   1,
   2,
   'k' => [
      3,
      4,
   ],
];
function f() {
    return array(
       'a' => 1,
       'b' => 2,
    );
}
$b = [1,
   2
];
"#
    );
}

#[test]
fn array_indent_config_6() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"#,
            r#"{"indent": 1}"#,
            ARRAY_INDENT_INPUT,
        ),
        r#"<?php
$a = [
 1,
 2,
 'k' => [
  3,
  4,
 ],
];
function f() {
    return array(
     'a' => 1,
     'b' => 2,
    );
}
$b = [1,
 2
];
"#
    );
}
