//! Cases of the Slevomat sniffs about conditions, closures and classes, also
//! where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    AttributeAndTargetSpacing, DisallowEqualOperators, DisallowLateStaticBindingForConstants,
    EarlyExit, ReadonlyClass, ReferenceThrowableOnly, RequireAbstractOrFinal, RequireArrowFunction,
    StaticClosure, TypeCast, UselessIfConditionWithReturn, UselessTernaryOperator,
};
use ecs_rust::stream::Stream;

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    assert_eq!(fix(f, src), want);
    assert_eq!(fix(f, want), want, "a second run changes the result");
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_eq!(fix(f, src), src);
}

#[test]
fn useless_ternary_operator() {
    let f = &UselessTernaryOperator;
    assert_fixes(f, "<?php $a = $b > 1 ? true : false;", "<?php $a = $b > 1;");
    assert_fixes(
        f,
        "<?php a($b && !$c ? false : true, 1);",
        "<?php a(!$b || $c, 1);",
    );
    assert_fixes(
        f,
        "<?php return $a . $b == $c ? false : true;",
        "<?php return $a . $b != $c;",
    );
    assert_keeps(f, "<?php $a = $b ? true : false;");
    // as PHP: the value of the second branch is not looked at
    assert_fixes(f, "<?php $a = $b > 1 ? true : true;", "<?php $a = $b > 1;");
    assert_fixes(
        f,
        "<?php $a = $b > 1 ? false : false;",
        "<?php $a = $b <= 1;",
    );
    // these are not boolean
    assert_keeps(f, "<?php $a = $b[$c > 1] ? true : false;");
    assert_keeps(f, "<?php $a = $b & $c == 1 ? true : false;");
    assert_keeps(f, "<?php $a = $b ?? $c > 1 ? true : false;");
    // the last value is more than true or false
    assert_keeps(f, "<?php $a = $b > 1 ? true : false || $c;");
}

#[test]
fn negated_conditions() {
    let negated = |condition: &str| {
        let fixed = fix(
            &UselessTernaryOperator,
            &format!("<?php $x = {condition} ? false : true;"),
        );
        fixed["<?php $x = ".len()..fixed.len() - 1].to_string()
    };
    assert_eq!(negated("$a === 1"), "$a !== 1");
    assert_eq!(negated("$a || b($c)"), "!$a && !b($c)");
    assert_eq!(negated("($a || $b) && $c"), "(!$a && !$b) || !$c");
    assert_eq!(negated("!($a || $b) && $c"), "($a || $b) || !$c");
    assert_eq!(negated("$a && $b || $c"), "!($a && $b || $c)");
    assert_eq!(
        negated("$a instanceof B && $c"),
        "!($a instanceof B) || !$c"
    );
    assert_eq!(negated("$a + 1 && $c"), "!($a + 1) || !$c");
    assert_eq!(negated("!$a == $b"), "!(!$a == $b)");
    assert_eq!(negated("$a[$b > 1] > 2"), "$a[$b > 1] <= 2");
    assert_eq!(negated("$a == $b > 1"), "!($a == $b > 1)");
    assert_eq!(negated("!($a = b()) && $c"), "($a = b()) || !$c");
}

#[test]
fn early_exit_negates_operators_in_brackets() {
    let source = |condition: &str| {
        format!("<?php\nfunction a()\n{{\n    if ({condition}) {{\n        b();\n    }}\n}}\n")
    };
    // Slevomat crashes on these
    for condition in [
        "a($b && $c)",
        "$a->b($c || $d)",
        "!a($b && $c)",
        "$a === ($b && $c)",
        "($a && $b) === $c",
        "a($b && $c) || $d",
        "isset($a) && b($a && $c)",
        "\"\"(&&)",
    ] {
        assert_keeps(&EarlyExit, &source(condition));
    }
    for (condition, negated) in [
        ("($a && $b)", "(!$a || !$b)"),
        ("(($a && $b))", "((!$a || !$b))"),
        ("($a && $b) || $c", "(!$a || !$b) && !$c"),
    ] {
        let fixed = fix(&EarlyExit, &source(condition));
        assert!(
            fixed.contains(&format!("if ({negated}) {{\n\t\treturn;")),
            "{fixed}"
        );
    }
}

#[test]
fn useless_if_condition_with_return() {
    let f = &UselessIfConditionWithReturn;
    assert_fixes(
        f,
        "<?php if ($a > 1) { return true; } return false;",
        "<?php return $a > 1;",
    );
    assert_fixes(
        f,
        "<?php if ($a > 1) { return \\false; } else { return \\true; }",
        "<?php return $a <= 1;",
    );
    assert_keeps(f, "<?php if ($a) { return true; } return false;");
    assert_keeps(f, "<?php if ($a > 1) { return true; } return true;");
    assert_keeps(
        f,
        "<?php if ($a > 1) { /* b */ return true; } return false;",
    );
    // the last return also belongs to the if before it
    assert_keeps(
        f,
        "<?php if ($a) { b(); } else if ($c > 1) { return true; } return false;",
    );
    assert_keeps(
        f,
        "<?php if ($a) { b(); } elseif ($c > 1) { return true; } return false;",
    );
}

#[test]
fn static_closure() {
    let f = &StaticClosure;
    assert_fixes(
        f,
        "<?php a(function () {});",
        "<?php a(static function () {});",
    );
    assert_fixes(f, "<?php a(fn () => 1);", "<?php a(static fn () => 1);");
    assert_keeps(f, "<?php a(function () { return $this->b; });");
    assert_keeps(f, "<?php a(fn () => \"$this->b\");");
    assert_keeps(f, "<?php Closure::bind(function () {}, $a);");
    assert_keeps(f, "<?php (function () {})->call($a);");
    assert_keeps(f, "<?php a(fn () => $$b);");
    assert_keeps(f, "<?php a(fn () => require $b);");
}

#[test]
fn require_arrow_function() {
    let f = &RequireArrowFunction::default();
    assert_fixes(
        f,
        "<?php a(function ($b) use ($c): int {\n    return $b + $c;\n});",
        "<?php a(fn ($b): int => $b + $c);",
    );
    assert_fixes(
        f,
        "<?php a(function () { return function () { return new class { public $b; }; }; });",
        "<?php a(fn () => fn () => new class { public $b; });",
    );
    assert_keeps(f, "<?php a(function () use (&$b) { return $b; });");
    assert_keeps(f, "<?php a(function () { return; });");
    assert_keeps(f, "<?php a(function () {\n    // why\n    return 1;\n});");
    assert_keeps(f, "<?php a(function () use ($b) { return include $c; });");
    assert_keeps(f, "<?php #[A(static function () { return 1; })] class B {}");
}

#[test]
fn require_abstract_or_final() {
    let f = &RequireAbstractOrFinal;
    assert_fixes(f, "<?php class A {}", "<?php final class A {}");
    assert_fixes(
        f,
        "<?php readonly class A {}",
        "<?php readonly final class A {}",
    );
    assert_keeps(
        f,
        "<?php abstract class A {} interface B {} $a = new class {}; A::class;",
    );
    assert_keeps(f, "<?php class A {} final class B extends A {}");
}

#[test]
fn readonly_class() {
    let f = &ReadonlyClass;
    assert_fixes(
        f,
        "<?php final class A { private readonly int $a; function __construct(public readonly int $b) {} }",
        "<?php final readonly class A { private int $a; function __construct(public int $b) {} }",
    );
    // without another modifier the property would be invalid
    assert_fixes(
        f,
        "<?php final class A { readonly int $a; }",
        "<?php final readonly class A { public int $a; }",
    );
    assert_keeps(
        f,
        "<?php final class A { private readonly int $a; private int $b; }",
    );
    assert_keeps(f, "<?php class A { private readonly int $a; }");
    assert_keeps(
        f,
        "<?php final class A extends B { private readonly int $a; }",
    );
    assert_keeps(f, "<?php final class A { use B; private readonly int $a; }");
    assert_keeps(f, "<?php final class A {}");
}

#[test]
fn reference_throwable_only() {
    let f = &ReferenceThrowableOnly;
    assert_fixes(
        f,
        "<?php try {} catch (Exception $e) {}",
        "<?php try {} catch (\\Throwable $e) {}",
    );
    assert_fixes(
        f,
        "<?php namespace A; use Exception; function b(Exception $c, \\Exception $d) {}",
        "<?php namespace A; use Exception; function b(\\Throwable $c, \\Throwable $d) {}",
    );
    assert_keeps(f, "<?php namespace A; try {} catch (Exception $e) {}");
    assert_keeps(
        f,
        "<?php class A extends Exception {} throw new \\Exception();",
    );
    assert_keeps(
        f,
        "<?php try {} catch (\\Exception $e) {} catch (\\Throwable $e) {}",
    );
    // PHP rejects "\Throwable|\Throwable"
    assert_keeps(f, "<?php function a(\\Exception|\\Throwable $b) {}");
}

#[test]
fn attribute_and_target_spacing() {
    let f = &AttributeAndTargetSpacing::default();
    assert_fixes(f, "<?php\n#[A] class B {}", "<?php\n#[A]\nclass B {}");
    assert_fixes(f, "<?php\n#[A]\n\n\nclass B {}", "<?php\n#[A]\nclass B {}");
    assert_keeps(f, "<?php\n#[A] #[B]\nclass C {}");
    assert_fixes(
        f,
        "<?php\n#[A]\n// why\nclass B {}",
        "<?php\n#[A]\nclass B {}",
    );
}

#[test]
fn casts_and_operators() {
    assert_fixes(
        &TypeCast,
        "<?php $a = (boolean) $b . ( INTEGER )$c . (real) $d . (binary) $e;",
        "<?php $a = (bool) $b . (int)$c . (float) $d . $e;",
    );
    assert_fixes(
        &DisallowEqualOperators,
        "<?php $a == $b != $c <> $d;",
        "<?php $a === $b !== $c !== $d;",
    );
    assert_fixes(
        &DisallowLateStaticBindingForConstants,
        "<?php static::A . static::b() . static::$c . static::class;",
        "<?php self::A . static::b() . static::$c . static::class;",
    );
}
