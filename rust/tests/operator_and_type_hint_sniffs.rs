//! Cases of the Slevomat sniffs for operators, type hints, closures and
//! useless variables, also where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ArrowFunctionDeclaration, LanguageConstructWithParentheses, NamedArgumentSpacing,
    NamespaceSpacing, NegationOperatorSpacing, NullableTypeForNullDefaultValue,
    ParameterTypeHintSpacing, RequireNullCoalesceEqualOperator, RequireNullCoalesceOperator,
    ReturnTypeHintSpacing, SpreadOperatorSpacing, TrailingArrayComma,
    UnusedInheritedVariablePassedToClosure, UselessVariable,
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
fn language_construct_with_parentheses() {
    let f = &LanguageConstructWithParentheses;
    assert_fixes(f, "<?php return($a);", "<?php return $a;");
    assert_fixes(f, "<?php return (($a));", "<?php return $a;");
    assert_fixes(
        f,
        "<?php foo(print ($a)); $b = [yield ($a)];",
        "<?php foo(print $a); $b = [yield $a];",
    );
    assert_fixes(f, "<?php exit(); foo(die ( ));", "<?php exit; foo(die  );");
    assert_fixes(f, "<?php yield from ($a);", "<?php yield from $a;");
    assert_keeps(f, "<?php return ($a) . $b; exit(1); echo ($a), 1;");
    assert_keeps(
        f,
        "<?php function exit(); $a->print(1); $b->exit(); a\\exit();",
    );
}

#[test]
fn require_null_coalesce_equal_operator() {
    let f = &RequireNullCoalesceEqualOperator;
    assert_fixes(f, "<?php $a = $a ?? $b;", "<?php $a ??= $b;");
    assert_fixes(
        f,
        "<?php $a->b['c'] = $a->b['c'] ?? foo();",
        "<?php $a->b['c'] ??= foo();",
    );
    assert_fixes(
        f,
        "<?php static::$a = static::$a ?? 1;",
        "<?php static::$a ??= 1;",
    );
    assert_keeps(f, "<?php $a = $b ?? $a; $a->b = $b ?? 1;");
    assert_keeps(f, "<?php $a = $a ?? $b + 1; $a = $a ?? $b ?? $c;");
    assert_keeps(f, "<?php A = A ?? 1;");
}

#[test]
fn require_null_coalesce_equal_operator_keeps_meaning() {
    let f = &RequireNullCoalesceEqualOperator;
    assert_keeps(f, "<?php $a = $a ?? $b ? 1 : 2;");
    assert_keeps(f, "<?php static $a = $a ?? 1;");
    assert_keeps(f, "<?php $a[$i++] = $a[$i++] ?? 1;");
}

#[test]
fn require_null_coalesce_operator() {
    let f = &RequireNullCoalesceOperator;
    assert_fixes(
        f,
        "<?php $a = isset($b[1]) ? $b[1] : 2;",
        "<?php $a = $b[1] ?? 2;",
    );
    assert_fixes(f, "<?php $a = $b !== null ? $b : 2;", "<?php $a = $b ?? 2;");
    assert_fixes(f, "<?php $a = $b === null ? 2 : $b;", "<?php $a = $b ?? 2;");
    assert_fixes(f, "<?php $a = null === $b ? 2 : $b;", "<?php $a = $b ?? 2;");
    assert_fixes(
        f,
        "<?php foo($a->b() !== null ? $a->b() : A::B);",
        "<?php foo($a->b() ?? A::B);",
    );
    assert_fixes(
        f,
        "<?php $a = (bool) isset($b) ? $b : 1;",
        "<?php $a = $b ?? 1;",
    );
    assert_keeps(
        f,
        "<?php $a = !isset($b) ? $b : 1; $a = $c && isset($b) ? $b : 1;",
    );
    assert_keeps(f, "<?php $a = isset($b, $c) ? $b : 1;");
    assert_keeps(
        f,
        "<?php $a = $b !== null ? $c : 1; $a = $b == null ? 1 : $b;",
    );
    assert_keeps(f, "<?php $a = $b === null ? 1 : $b . 1;");
}

#[test]
fn require_null_coalesce_operators_with_variable_names() {
    assert_fixes(
        &RequireNullCoalesceOperator,
        "<?php $a = $b->${'c'}[0]->$$d::$e->{'f'} === null ? 1 : $b->${'c'}[0]->$$d::$e->{'f'};",
        "<?php $a = $b->${'c'}[0]->$$d::$e->{'f'} ?? 1;",
    );
    assert_fixes(
        &RequireNullCoalesceEqualOperator,
        "<?php $b->${'c'}[0]->$$d = $b->${'c'}[0]->$$d ?? 1;",
        "<?php $b->${'c'}[0]->$$d ??= 1;",
    );
}

#[test]
fn require_null_coalesce_operator_in_arrow_function_branch() {
    assert_fixes(
        &RequireNullCoalesceOperator,
        "<?php $a = $b === null ? fn (): int => 1 : $b;",
        "<?php $a = $b ?? fn (): int => 1;",
    );
}

#[test]
fn require_null_coalesce_operator_keeps_meaning() {
    let f = &RequireNullCoalesceOperator;
    assert_fixes(
        f,
        "<?php $a = isset($b[$c instanceof D]) ? $b[$c instanceof D] : 1;",
        "<?php $a = $b[$c instanceof D] ?? 1;",
    );
    assert_keeps(
        f,
        "<?php $a = 1 . isset($b) ? $b : 2; $a = $c + $b === null ? 1 : $b;",
    );
    assert_keeps(f, "<?php $a = (int) $b === null ? 1 : $b;");
    assert_keeps(f, "<?php $a = $b === null ?: $b;");
    assert_keeps(f, "<?php $a = $b === null ? $c ?: 1 : $b;");
    assert_keeps(f, "<?php $a = $b === null ? null : $b ?? 2;");
}

#[test]
fn arrow_function_declaration() {
    let f = &ArrowFunctionDeclaration::default();
    assert_fixes(f, "<?php fn($a)=>$a;", "<?php fn ($a) => $a;");
    assert_fixes(
        f,
        "<?php fn  &($a): int\n    =>  fn() => 1;",
        "<?php fn &($a): int => fn () => 1;",
    );
    assert_fixes(
        f,
        "<?php fn ($a) // b\n    => $a;",
        "<?php fn ($a) // b\n => $a;",
    );
    assert_keeps(f, "<?php fn ($a = ['b'=>1]) => ['b'=>1];");
}

#[test]
fn named_argument_spacing() {
    let f = &NamedArgumentSpacing;
    assert_fixes(
        f,
        "<?php foo(a : 1, class:2);",
        "<?php foo(a: 1, class: 2);",
    );
    assert_keeps(f, "<?php $a ? B : C; foo($a ? B : C); foo(B::C);");
}

#[test]
fn unused_inherited_variable_passed_to_closure() {
    let f = &UnusedInheritedVariablePassedToClosure;
    assert_fixes(
        f,
        "<?php function () use ($a) {};",
        "<?php function ()  {};",
    );
    assert_fixes(
        f,
        "<?php function () use ($a, &$b, $c) { $b; };",
        "<?php function () use (&$b) { $b; };",
    );
    // the sniff does not know that the file can use it
    assert_fixes(
        f,
        "<?php function () use ($a) { include 'b.php'; };",
        "<?php function ()  { include 'b.php'; };",
    );
    assert_fixes(
        f,
        "<?php function () use ($a) { A::$a; function ($a) { $a; }; };",
        "<?php function ()  { A::$a; function ($a) { $a; }; };",
    );
    assert_fixes(
        f,
        "<?php function () use ($a, $b) { compact('a'); };",
        "<?php function () use ($a) { compact('a'); };",
    );
    assert_keeps(
        f,
        "<?php function () use ($a) { fn () => $a; }; function () use ($a) { \"$a\"; }; function () use ($a) { \"${a}\"; };",
    );
    assert_keeps(
        f,
        "<?php function () use ($a) { function () use ($a) { $a; }; }; function () use ($a) { get_defined_vars(); };",
    );
}

#[test]
fn unused_inherited_variable_keeps_unclear_use() {
    let f = &UnusedInheritedVariablePassedToClosure;
    assert_keeps(f, "<?php function () use ($a) { $$b; };");
    assert_keeps(
        f,
        "<?php function () use ($a) { compact($b); }; function () use ($a) { `ls $a`; };",
    );
}

#[test]
fn negation_operator_spacing() {
    let f = &NegationOperatorSpacing::default();
    assert_fixes(
        f,
        "<?php $a = - $b; foo(-  1); $a * - 1; (int) - $a;",
        "<?php $a = -$b; foo(-1); $a * -1; (int) -$a;",
    );
    assert_keeps(
        f,
        "<?php $a - $b; foo() - 1; $a[0] - 1; 'a' - 1; A - 1; __LINE__ - 1; A::B - 1; $a->b - 1;",
    );
}

#[test]
fn negation_operator_spacing_keeps_double_minus() {
    let f = &NegationOperatorSpacing::default();
    assert_keeps(f, "<?php $a = - -$b;");
    assert_keeps(f, "<?php $a = - --$b;");
}

#[test]
fn spread_operator_spacing() {
    let f = &SpreadOperatorSpacing::default();
    assert_fixes(
        f,
        "<?php foo(... $a); function foo(... $a) {} [...\n$a];",
        "<?php foo(...$a); function foo(...$a) {} [...$a];",
    );
    assert_keeps(f, "<?php foo(...);");
}

#[test]
fn nullable_type_for_null_default_value() {
    let f = &NullableTypeForNullDefaultValue;
    assert_fixes(
        f,
        "<?php function a(int $b = null, B\\C &$c = \\NULL, A|B $d = null) {}",
        "<?php function a(?int $b = null, ?B\\C &$c = \\NULL, A|B|null $d = null) {}",
    );
    assert_fixes(
        f,
        "<?php function a(A&B $c = null) {}",
        "<?php function a((A&B)|null $c = null) {}",
    );
    assert_keeps(
        f,
        "<?php function a(?int $b = null, mixed $c = null, null|int $d = null, $e = null, int $f = 1) {}",
    );
}

#[test]
fn nullable_type_for_null_default_value_can_be_suppressed() {
    assert_keeps(
        &NullableTypeForNullDefaultValue,
        "<?php /** @phpcsSuppress SlevomatCodingStandard.TypeHints */ function a(int $b = null) {}",
    );
}

#[test]
fn parameter_type_hint_spacing() {
    let f = &ParameterTypeHintSpacing;
    assert_fixes(
        f,
        "<?php function a(? int  $b, A&$c, A|B   ...$d) {}",
        "<?php function a(?int $b, A &$c, A|B ...$d) {}",
    );
    assert_keeps(f, "<?php function a(  $b, public int $c) { $d = A  & $b; }");
}

#[test]
fn return_type_hint_spacing() {
    let f = &ReturnTypeHintSpacing::default();
    assert_fixes(
        f,
        "<?php function a()  :  ?  int {} fn ():int => 1; function () use ($a) :A {};",
        "<?php function a(): ?int {} fn (): int => 1; function () use ($a): A {};",
    );
    assert_keeps(f, "<?php function a() {} $a ? foo() : 1;");
}

#[test]
fn trailing_array_comma() {
    let f = &TrailingArrayComma::default();
    assert_fixes(
        f,
        "<?php [\n1\n]; array(\n1 // a\n);",
        "<?php [\n1,\n]; array(\n1, // a\n);",
    );
    assert_fixes(
        f,
        "<?php if ($a) {} [\n$a\n] = $b;",
        "<?php if ($a) {} [\n$a,\n] = $b;",
    );
    assert_keeps(
        f,
        "<?php [\n1]; [1, 2]; [\n]; [\n1,\n]; $a[\n1\n]; foo(\n1\n);",
    );
}

#[test]
fn namespace_spacing() {
    let f = &NamespaceSpacing::default();
    assert_fixes(
        f,
        "<?php  namespace A;\nuse B;",
        "<?php\n\nnamespace A;\n\nuse B;",
    );
    assert_fixes(
        f,
        "<?php // a\n\n\nnamespace A {}",
        "<?php // a\n\nnamespace A {}",
    );
    assert_fixes(
        f,
        "<?php declare(strict_types=1);\nnamespace A; // b\n",
        "<?php declare(strict_types=1);\n\nnamespace A;\n\n// b\n",
    );
    assert_keeps(f, "<?php \nnamespace\\foo();");
}

#[test]
fn useless_variable() {
    let f = &UselessVariable;
    assert_fixes(
        f,
        "<?php function a() { $a = 1; return $a; }",
        "<?php function a() { return 1; }",
    );
    assert_fixes(
        f,
        "<?php function a() { $a .= 'b' . 'c'; return $a; }",
        "<?php function a() { return $a . 'b' . 'c'; }",
    );
    assert_fixes(f, "<?php $a = [1]; return $a;", "<?php return [1];");
    assert_keeps(f, "<?php function a($a) { $a = 1; return $a; }");
    assert_keeps(f, "<?php function a() { static $a; $a = 1; return $a; }");
    assert_keeps(f, "<?php function &a() { $a = 1; return $a; }");
    assert_keeps(f, "<?php function a() { $a = 1; $a = 2; return $a; }");
    assert_keeps(
        f,
        "<?php function a() { if ($b) { $a = 1; } $a = 2; return $a; }",
    );
    assert_keeps(
        f,
        "<?php function a() { /** @var int $a */ $a = 1; return $a; }",
    );
    assert_keeps(f, "<?php function a() { $b = $a = 1; return $a; }");
    assert_keeps(f, "<?php function a() { $a = 1; b(); return $a; }");
}

#[test]
fn useless_variable_keeps_meaning() {
    let f = &UselessVariable;
    assert_fixes(
        f,
        "<?php function a() { $a=1; return $a; }",
        "<?php function a() { return 1; }",
    );
    assert_fixes(
        f,
        "<?php function a() { $a *= 1 + 2; return $a; }",
        "<?php function a() { return $a * (1 + 2); }",
    );
    assert_fixes(
        f,
        "<?php function a() { $a-=-1; return $a; }",
        "<?php function a() { return $a- -1; }",
    );
    assert_keeps(
        f,
        "<?php function a() { global $b, $a; $a = 1; return $a; }",
    );
    assert_keeps(f, "<?php function a() { $c = &$a; $a = 1; return $a; }");
    assert_keeps(f, "<?php function a() { $a = &$b; return $a; }");
    assert_keeps(f, "<?php function () use (&$a) { $a = 1; return $a; };");
    assert_keeps(f, "<?php function a() { $a = $b or $c; return $a; }");
    assert_keeps(
        f,
        "<?php function a() { try { $a = 1; return $a; } finally { b($a); } }",
    );
    assert_keeps(f, "<?php if ($b) $a = 1; return $a;");
    assert_keeps(
        f,
        "<?php function a() { $_SESSION = []; return $_SESSION; }",
    );
}
