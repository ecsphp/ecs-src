//! Slevomat's rules for lines, imports and early exits, with the results that ECS
//! itself gives, apart from where it breaks the code.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    AlphabeticallySortedUses, DeclareStrictTypesSniff, EarlyExit, RequireMultiLineCall,
    RequireMultiLineTernaryOperator, RequireSingleLineCall, RequireSingleLineCondition,
    RequireSingleLineMethodSignature,
};
use ecs_rust::runner::fix_source;

fn fix(f: impl Fixer + 'static, src: &str) -> String {
    String::from_utf8(fix_source(&[Box::new(f)], src.as_bytes()).0).unwrap()
}

fn assert_fixes<F: Fixer + 'static>(f: fn() -> F, src: &str, want: &str) {
    assert_eq!(fix(f(), src), want);
    assert_eq!(fix(f(), want), want, "a second run changes the result");
}

fn assert_keeps(f: impl Fixer + 'static, src: &str) {
    assert_eq!(fix(f, src), src);
}

#[test]
fn early_exit() {
    assert_fixes(
        || EarlyExit,
        r##"<?php
function a($a, $b)
{
    if ($a && !$b) {
        foo();
    }
}

function b($a)
{
    foreach ($a as $x) {
        if ($x > 1) {
            bar($x);
        }
    }
}

function c($a)
{
    if ($a) {
        return 1;
    } else {
        return 2;
    }
}
"##,
        r##"<?php
function a($a, $b)
{
    if (!$a || $b) {
		return;
	}

	foo();
}

function b($a)
{
    foreach ($a as $x) {
        if ($x <= 1) {
			continue;
		}

		bar($x);
    }
}

function c($a)
{
    if ($a) {
        return 1;
    }

	return 2;
}
"##,
    );
    // the code before the "if" would be copied into each new line
    assert_keeps(
        EarlyExit,
        r##"<?php
function a($b)
{
    $c = 1; foreach ($b as $s) { if ($s) { $s->v = 1; } }
}
"##,
    );
}

#[test]
fn require_multi_line_ternary_operator() {
    assert_fixes(
        || RequireMultiLineTernaryOperator,
        r##"<?php
$a = $someLongConditionName && $anotherLongConditionName ? $valueWhenTrueThatIsLong : $valueWhenFalseThatIsLong;
$b = $c ? 1 : 2;
"##,
        r##"<?php
$a = $someLongConditionName && $anotherLongConditionName
	? $valueWhenTrueThatIsLong
	: $valueWhenFalseThatIsLong;
$b = $c
	? 1
	: 2;
"##,
    );
}

#[test]
fn require_single_line_condition() {
    assert_fixes(
        || RequireSingleLineCondition,
        r##"<?php
if ($a
    && $b
) {
    foo();
}
while (
    $c
) {
}
"##,
        r##"<?php
if ($a && $b) {
    foo();
}
while ($c) {
}
"##,
    );
}

#[test]
fn require_multi_line_call() {
    assert_fixes(
        RequireMultiLineCall::default,
        r##"<?php
$result = someFunctionWithAVeryLongName($firstArgumentWithLongName, $secondArgumentWithLongName, $thirdArgumentThatIsAlsoQuiteLong, $fourth);
foo($a, $b);
"##,
        r##"<?php
$result = someFunctionWithAVeryLongName(
	$firstArgumentWithLongName,
	$secondArgumentWithLongName,
	$thirdArgumentThatIsAlsoQuiteLong,
	$fourth
);
foo($a, $b);
"##,
    );
    // the sniff indents the lines of a string as well
    assert_fixes(
        RequireMultiLineCall::default,
        r##"<?php
foo('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', <<<X
    a

    b
    X);
"##,
        r##"<?php
foo(
	'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
	<<<X
	a

		b
	X
);
"##,
    );
}

#[test]
fn require_single_line_call() {
    assert_fixes(
        RequireSingleLineCall::default,
        r##"<?php
foo(
    $a,
    $b
);
$x = bar(
    1, // one
    2
);
"##,
        r##"<?php
foo($a, $b);
$x = bar(
    1, // one
    2
);
"##,
    );
}

#[test]
fn alphabetically_sorted_uses() {
    assert_fixes(
        AlphabeticallySortedUses::default,
        r##"<?php
namespace A;

use Foo\Zed;
use Bar\Baz;
use function strlen;
use Abc;
"##,
        r##"<?php
namespace A;

use Abc;
use Bar\Baz;
use Foo\Zed;
use function strlen;
"##,
    );
}

#[test]
fn declare_strict_types() {
    assert_fixes(
        DeclareStrictTypesSniff::default,
        r##"<?php
namespace A;

foo();
"##,
        r##"<?php

declare(strict_types = 1);

namespace A;

foo();
"##,
    );
    assert_fixes(
        DeclareStrictTypesSniff::default,
        r##"<?php declare(strict_types=0);
foo();
"##,
        r##"<?php

declare(strict_types = 1);

foo();
"##,
    );
    // PHP wants the declare first, before any byte order mark
    assert_keeps(
        DeclareStrictTypesSniff::default(),
        r##"﻿<?php
foo();
"##,
    );
    // PHP wants the declare first, before any HTML
    assert_keeps(
        DeclareStrictTypesSniff::default(),
        r##"<b>
<?php foo(); ?>
</b>
"##,
    );
}

#[test]
fn require_single_line_method_signature() {
    assert_fixes(
        || RequireSingleLineMethodSignature,
        r##"<?php
class A
{
    public function foo(
        int $a,
        string $b
    ): void {
    }
}
"##,
        r##"<?php
class A
{
	public function foo(int $a, string $b): void {
    }
}
"##,
    );
}
