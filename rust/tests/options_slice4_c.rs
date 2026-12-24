//! Options of the Slevomat control structure sniffs; the expected code comes
//! from blink.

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

#[test]
fn catch_exceptions_order_case_sensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | C | \a\A | \a\B | b $e) {
} catch (Abd | Zed | abc $e) {
}
"#
    );
}

#[test]
fn catch_exceptions_order_case_insensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": false}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | \a\A | \a\B | b | C $e) {
} catch (abc | Abd | Zed $e) {
}
"#
    );
}

#[test]
fn catch_exceptions_order_other_value() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": "yes"}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | \a\A | \a\B | b | C $e) {
} catch (abc | Abd | Zed $e) {
}
"#
    );
}

#[test]
fn useless_if_condition_assumes_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": true}"#,
            r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    if ($a->isIt() && $b) {
        return false;
    } else {
        return true;
    }
}
function c($a) {
    if ($a === 1) {
        return true;
    }
    return false;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#,
        ),
        r#"<?php
function a($a, $b) {
    return $a;
}
function b($a, $b) {
    return !$a->isIt() || !$b;
}
function c($a) {
    return $a === 1;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#
    );
}

#[test]
fn useless_if_condition_does_not_assume_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": false}"#,
            r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    if ($a->isIt() && $b) {
        return false;
    } else {
        return true;
    }
}
function c($a) {
    if ($a === 1) {
        return true;
    }
    return false;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#,
        ),
        r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    return !$a->isIt() || !$b;
}
function c($a) {
    return $a === 1;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#
    );
}

#[test]
fn require_yoda_always_variable_on_right() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff"#,
            r#"{"alwaysVariableOnRight": true}"#,
            r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
$a === 1;
foo() === $a;
$a === $b;
A::B === $a;
$a->b === self::C;
"#,
        ),
        r#"<?php
foo() === $a;
$a == $b->c();
A::b() !== $a;
1 === $a;
foo() === $a;
$a === $b;
A::B === $a;
self::C === $a->b;
"#
    );
}

#[test]
fn require_yoda_not_always_variable_on_right() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff"#,
            r#"{"alwaysVariableOnRight": false}"#,
            r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
$a === 1;
foo() === $a;
$a === $b;
A::B === $a;
$a->b === self::C;
"#,
        ),
        r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
1 === $a;
foo() === $a;
$a === $b;
A::B === $a;
self::C === $a->b;
"#
    );
}

#[test]
fn require_null_safe_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff"#,
            r#"{"enable": false}"#,
            r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#,
        ),
        r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#
    );
}

#[test]
fn require_null_safe_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff"#,
            r#"{"enable": true}"#,
            r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#,
        ),
        r#"<?php
$a = $b?->c();
if ($d !== null && $d->e() === 1) {
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"enable": false, "checkIfConditions": true}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_checks_if_conditions() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"checkIfConditions": true}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a ??= 1;
$b ??= 2;
function f($c) {
    $c->d['e'] ??= call(
		1,
		2
	);
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g ??= 3;
    }
    self::$h ??= [];
    $i ??= $j ??= 4;
    $k ??= 1;
    $l ??= 1;
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_enabled_without_if_conditions() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"enable": true, "checkIfConditions": false}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a ??= 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g ??= 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j ??= 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_if_conditions_with_tabs() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"checkIfConditions": true}"#,
            r#"<?php
class A
{
	public function b()
	{
		if ($this->c === null) {
			$this->c = new C(
				1
			);
		}
		foreach ($a as $b) {
			if ($b[0] === null) {
				$b[0] = 1;
			}
		}
	}
}
"#,
        ),
        r#"<?php
class A
{
	public function b()
	{
		$this->c ??= new C(
			1
		);
		foreach ($a as $b) {
			$b[0] ??= 1;
		}
	}
}
"#
    );
}

#[test]
fn early_exit_ignores_standalone_if_in_scope() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_one_line_trailing_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreOneLineTrailingIf": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if (!$b) {
			continue;
		}

		foo(function () {
			one();
			two();
		});
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if ($b) {
			foo();
		}
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_trailing_if_with_one_instruction() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreTrailingIfWithOneInstruction": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if ($b) {
			foo();
		}
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": true, "ignoreOneLineTrailingIf": true, "ignoreTrailingIfWithOneInstruction": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": false, "ignoreOneLineTrailingIf": false, "ignoreTrailingIfWithOneInstruction": false}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if (!$a) {
		return;
	}

	foo();
}
function b($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if (!$b) {
			continue;
		}

		foo(function () {
			one();
			two();
		});
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if (!$b) {
			continue;
		}

		foo();
    }
}
"#
    );
}

#[test]
fn require_multi_line_ternary_line_length_limit() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 40}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_line_length_limit_low() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16, "minExpressionsLength": 8}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"minExpressionsLength": 40}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_null() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 40, "minExpressionsLength": null}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_negative() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16, "minExpressionsLength": -5}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_single_line_condition_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 40}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_no_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 0}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_not_always_for_simple() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 40, "alwaysForSimpleConditions": false}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": ["if"]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) {
} elseif ($c || $d) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_while() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": [" while "]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while ($a && $b) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_do() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": ["do"]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while ($e && $f);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": []}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_multi_line_condition_min_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_all_lengths() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 0}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if (
	$a
	&& $b
) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif (
	$e
	xor $f
) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_operator_on_previous_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "booleanOperatorOnPreviousLine": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	(
		$bbbbbbbbbbbbbbbbbbbbbbbbb ||
		$ccccccccccccccccccccccc
	) and
	$d
) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	$bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa ||
	$bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_always_splits_all_parts() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"alwaysSplitAllConditionParts": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a
		&& $b
		&& $c
    ) {
    }
    if (
		$a
		&& $b
		|| $c
	) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_splits_all_parts_on_previous_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 0, "alwaysSplitAllConditionParts": true, "booleanOperatorOnPreviousLine": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if (
	$a &&
	$b
) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	(
		$bbbbbbbbbbbbbbbbbbbbbbbbb ||
		$ccccccccccccccccccccccc
	) and
	$d
) {
} elseif (
	$e xor
	$f
) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	$bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa ||
	$bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a &&
		$b
        &&
		$c
    ) {
    }
    if (
		$a
        &&
		$b ||
		$c
	) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["if"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_while() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["while"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_do() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["do"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;


if ($a) {
    $b = 1;


    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;


    while ($f) {
    }
}

$g = 1;


// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;


        for (;;) {
        }
    default:
        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_no_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 0}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;
    while ($f) {
    }
}

$g = 1;
// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;

    while ($f) {
    }
}

$g = 1;

// comment
switch ($g) {

    case 1:

        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }
    default:

        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfter": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }


    $e = 1;

    while ($f) {
    }
}


$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }


    case 2:
        $h = 1;

        for (;;) {
        }


    default:
        do {
        } while ($a);


        $i = 1;
}


$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_no_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfter": 0}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;

    while ($f) {
    }
}
$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }
    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfterLast": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;

    while ($f) {
    }

}

$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }

    default:
        do {
        } while ($a);

        $i = 1;

}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_control_structures() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["if", " foreach", "case"]}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;


    while ($f) {
    }
}

$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_only_default() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["default"], "linesCountBefore": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }


    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_unknown_structure() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["unless"]}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_all_counts() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 0, "linesCountBeforeFirst": 2, "linesCountAfter": 3, "linesCountAfterLast": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }



    $e = 1;
    while ($f) {
    }

}



$g = 1;
// comment
switch ($g) {


    case 1:


        try {
        } catch (E $e) {
        }



    case 2:
        $h = 1;
        for (;;) {
        }



    default:


        do {
        } while ($a);



        $i = 1;

}



$j = 1;
"#
    );
}

#[test]
fn jump_statements_spacing_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBefore": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;


    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;


            continue;
        }
        echo 2;


        break;
    }


    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;


            break;
        case 3:
            return 3;
        default:
            echo 4;


            return 4;
    }


    yield 1;
    yield 2;

    yield from $a;


    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_no_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBefore": 0}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;
        break;
    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;
            return 4;
    }
    yield 1;
    yield 2;
    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;
        case 2:
            echo 2;

            break;
        case 3:

            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfter": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;


    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;

}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;

        }
        echo 2;

        break;

    }

    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:
            return 1;

        case 2:
            echo 2;

            break;

        case 3:
            return 3;

        default:
            echo 4;

            return 4;

    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_before_first_in_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeWhenFirstInCaseOrDefault": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;
        case 2:
            echo 2;

            break;
        case 3:

            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_before_first_in_case_zero() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 2, "linesCountBeforeWhenFirstInCaseOrDefault": 0}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInCaseOrDefault": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;

        case 2:
            echo 2;

            break;

        case 3:
            return 3;

        default:
            echo 4;

            return 4;

    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_last_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInLastCaseOrDefault": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;


    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_both_cases() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInCaseOrDefault": 2, "linesCountAfterWhenLastInLastCaseOrDefault": 0, "linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;

}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;

        }
        echo 2;

        break;

    }

    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:
            return 1;


        case 2:
            echo 2;

            break;


        case 3:
            return 3;


        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_no_yield_stacking() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"allowSingleLineYieldStacking": false}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;

    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_jump_statements() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["return", "yield"], "linesCountBefore": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;


    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;


            return 4;
    }


    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_yield_from_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["yield_from"], "linesCountBefore": 2, "linesCountAfter": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;


    yield from $a;


    goto end;
    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_goto_and_throw() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["goto", "throw"], "linesCountBefore": 0, "linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;

    end:
    echo 1;
}
"#
    );
}
