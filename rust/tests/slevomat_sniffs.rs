//! Cases of the Slevomat sniffs, also where they differ from blink, which
//! breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    DisallowDirectMagicInvokeCall, DisallowStringExpressionPropertyFetch, LongTypeHints,
    ReferenceSpacing, RequireNonCapturingCatch, RequireNowdoc, RequireTrailingCommaInCall,
    RequireTrailingCommaInClosureUse, RequireTrailingCommaInDeclaration, ShortList,
    UselessLateStaticBinding, UselessSemicolon,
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
fn useless_semicolon() {
    let f = &UselessSemicolon;
    assert_fixes(f, "<?php\na();;\nb();", "<?php\na();\nb();");
    assert_fixes(f, "<?php\na();\n;\n\nb(); ; ;", "<?php\na();\n\nb();");
    assert_fixes(
        f,
        "<?php if ($a) {\n    ;b();\n};",
        "<?php if ($a) {b();\n}",
    );
    assert_fixes(
        f,
        "<?php class A { use B { c as d; }; };",
        "<?php class A { use B { c as d; }}",
    );
    assert_keeps(
        f,
        "<?php $a = function () {}; $b = new class {}; $c = match (1) {};",
    );
    assert_keeps(f, "<?php $a->{'b'}; use A\\{B, C};");
    assert_keeps(f, "<?php use function A\\{b, c}; use const A\\{D};");
}

#[test]
fn useless_semicolon_keeps_for_header_and_open_tag() {
    let f = &UselessSemicolon;
    assert_keeps(f, "<?php for (;;) {}");
    assert_keeps(f, "<?php for (;; $i = f($a)) {}");
    assert_fixes(f, "<?php ;echo 1;", "<?php echo 1;");
    assert_fixes(f, "<?php\n; echo 1;", "<?php\necho 1;");
}

#[test]
fn require_nowdoc() {
    let f = &RequireNowdoc;
    assert_fixes(
        f,
        "<?php $a = <<<EOT\na\nEOT;",
        "<?php $a = <<<'EOT'\na\nEOT;",
    );
    assert_fixes(
        f,
        "<?php $a = <<<\"EOT\"\n\\$a \\\\ \\'\nEOT;",
        "<?php $a = <<<'EOT'\n$a \\ \\'\nEOT;",
    );
    assert_keeps(f, "<?php $a = <<<EOT\n$a\nEOT;");
    assert_keeps(f, "<?php $a = <<<EOT\na\\n\nEOT;");
}

#[test]
fn require_nowdoc_indents_text_and_odd_labels() {
    let f = &RequireNowdoc;
    assert_fixes(
        f,
        "<?php $a = <<<EOT\n        a\tb\n    EOT;",
        "<?php $a = <<<'EOT'\n\t\ta   b\n    EOT;",
    );
    assert_fixes(
        f,
        "<?php $a = <<< EOT\n\\$a\nEOT;",
        "<?php $a = <<< EOT\n$a\nEOT;",
    );
    assert_eq!(
        fix(f, "<?php $a = <<<A\u{e9}\na\nA\u{e9};"),
        "<?php $a = <<<'A'\u{e9}\na\nA\u{e9};"
    );
}

#[test]
fn reference_spacing() {
    let f = &ReferenceSpacing::default();
    assert_fixes(
        f,
        "<?php function & a(array & $b) {} $c = & $d; $e = [& $f, 'g' => & A::$h];",
        "<?php function &a(array &$b) {} $c = &$d; $e = [&$f, 'g' => &A::$h];",
    );
    assert_fixes(
        f,
        "<?php foreach ($a as & $b) {} $c = function () use (& $d) {};",
        "<?php foreach ($a as &$b) {} $c = function () use (&$d) {};",
    );
    assert_keeps(f, "<?php $a = $b & $c; f($a & $b); $a = B & C;");
}

#[test]
fn short_list() {
    let f = &ShortList;
    assert_fixes(
        f,
        "<?php list($a, list($b)) = $c; foreach ($d as LIST ($e)) {}",
        "<?php [$a, [$b]] = $c; foreach ($d as [$e]) {}",
    );
    assert_keeps(f, "<?php $a->list($b); A::list($b);");
}

#[test]
fn disallow_direct_magic_invoke_call() {
    let f = &DisallowDirectMagicInvokeCall;
    assert_fixes(f, "<?php $a->__invoke($b);", "<?php $a($b);");
    assert_fixes(f, "<?php a()\n    ->__INVOKE ();", "<?php a()\n    ();");
    assert_fixes(f, "<?php (new A)->__invoke();", "<?php (new A)();");
    assert_fixes(
        f,
        "<?php new A\\B()->__invoke($c);",
        "<?php new A\\B()($c);",
    );
    assert_keeps(f, "<?php $a::__invoke(); parent::__invoke(); $a->__invoke;");
}

#[test]
fn magic_invoke_call_that_would_call_something_else() {
    let f = &DisallowDirectMagicInvokeCall;
    assert_keeps(f, "<?php $this->a->__invoke();");
    assert_keeps(f, "<?php $this->$a->__invoke();");
    assert_keeps(f, "<?php $this->{'a'}->__invoke();");
    assert_keeps(f, "<?php A::$b->__invoke();");
    assert_keeps(f, "<?php A->__invoke();");
}

#[test]
fn require_trailing_comma_in_call() {
    let f = &RequireTrailingCommaInCall::default();
    assert_fixes(
        f,
        "<?php a(\n    b(\n        1\n    ), // c\n    $d // e\n);",
        "<?php a(\n    b(\n        1,\n    ), // c\n    $d, // e\n);",
    );
    assert_fixes(f, "<?php new static(\n$a\n);", "<?php new static(\n$a,\n);");
    assert_keeps(
        f,
        "<?php a(1); a(\n1); a(\n); array(\n1\n); function a(\n$b\n) {}",
    );
}

#[test]
fn no_trailing_comma_where_php_rejects_it() {
    let f = &RequireTrailingCommaInCall::default();
    assert_keeps(f, "<?php if ($a) (\n$b\n)->c();");
    assert_keeps(f, "<?php $a = (string) (\n$b\n);");
    assert_keeps(f, "<?php $a = b(\n...\n);");
    assert_keeps(f, "<?php eval(\n$a\n);");
    assert_fixes(f, "<?php $a->eval(\n$b\n);", "<?php $a->eval(\n$b,\n);");
}

#[test]
fn require_trailing_comma_in_declaration() {
    let f = &RequireTrailingCommaInDeclaration::default();
    assert_fixes(
        f,
        "<?php function a($b,\n$c) {} fn (\n$d\n) => 1; function &e(\n$f\n) {}",
        "<?php function a($b,\n$c,) {} fn (\n$d,\n) => 1; function &e(\n$f,\n) {}",
    );
    assert_keeps(f, "<?php function a($b) {} function c(\n) {} d(\n1\n);");
}

#[test]
fn require_trailing_comma_in_closure_use() {
    let f = &RequireTrailingCommaInClosureUse::default();
    assert_fixes(
        f,
        "<?php function () use (\n$a\n) {};",
        "<?php function () use (\n$a,\n) {};",
    );
    assert_fixes(
        f,
        "<?php function () use (\n$a // b\n) {};",
        "<?php function () use (\n$a // b\n,) {};",
    );
    assert_keeps(f, "<?php function (\n$b\n) use ($a) {};");
    assert_keeps(f, "<?php function () use (\n$a, // b\n) {};");
}

#[test]
fn long_type_hints() {
    let f = &LongTypeHints;
    assert_fixes(
        f,
        "<?php /** @var Integer|null */",
        "<?php /** @var int|null */",
    );
    assert_fixes(
        f,
        "<?php /** @param array{integer: (boolean), a: callable(): integer} $integer */",
        "<?php /** @param array{integer: bool, a: callable(): int} $integer */",
    );
    assert_keeps(f, "<?php /** @param integer */");
    assert_keeps(f, "<?php /** An integer. @see boolean */");
    assert_fixes(
        f,
        "<?php\n    /**\n     * @return integer\n     */",
        "<?php\n    /**\n\t * @return int\n\t */",
    );
}

#[test]
fn long_type_hints_changes_two_per_run() {
    let src = "<?php /** @var array<integer, array<integer, integer>> */";
    let once = fix(&LongTypeHints, src);
    assert_eq!(once, "<?php /** @var array<int, array<int, integer>> */");
}

#[test]
fn long_type_hints_keeps_key_of_unsealed_shape() {
    assert_fixes(
        &LongTypeHints,
        "<?php /** @var array{a: A, ...<integer, string>} */",
        "<?php /** @var array{a: A, ...<int, string>} */",
    );
}

#[test]
fn require_non_capturing_catch() {
    let f = &RequireNonCapturingCatch::default();
    assert_fixes(
        f,
        "<?php try {} catch (A | B $e) {} catch (C $e) { echo $e; }",
        "<?php try {} catch (A | B) {} catch (C $e) { echo $e; }",
    );
    assert_fixes(
        f,
        "<?php function a() { try {} catch (A\n $e\n) {} } echo $e;",
        "<?php function a() { try {} catch (A\n) {} } echo $e;",
    );
    assert_keeps(f, "<?php try {} catch (A $e) {} finally { b($e); }");
    assert_keeps(f, "<?php try {} catch (A $e) {} return $e;");
    assert_keeps(f, "<?php try {} catch (A $e) { echo \"{$e}\"; }");
}

#[test]
fn catch_variable_that_is_read_in_other_ways() {
    let f = &RequireNonCapturingCatch::default();
    assert_keeps(f, "<?php try {} catch (A $e) { return compact('e'); }");
    assert_keeps(f, "<?php try {} catch (A $e) { return `ls $e`; }");
    assert_keeps(
        f,
        "<?php while ($a) { if ($e) { b(); } try {} catch (A $e) { continue; } }",
    );
    assert_fixes(
        f,
        "<?php foreach ($a as $e) { b($e); try {} catch (A $e) {} }",
        "<?php foreach ($a as $e) { b($e); try {} catch (A) {} }",
    );
}

#[test]
fn string_expression_property_fetch() {
    let f = &DisallowStringExpressionPropertyFetch;
    assert_fixes(f, "<?php $a->{'b'}->{\"c1\"}[0];", "<?php $a->b->c1[0];");
    for src in [
        "<?php $a->{'b c'};",
        "<?php $a->{'1b'};",
        "<?php $a->{\"b$c\"};",
        "<?php $a->{'b'}();",
        "<?php $a->{'b' . 'c'};",
        "<?php $a->{\"\x7f\"};",
    ] {
        assert_keeps(f, src);
    }
}

#[test]
fn useless_late_static_binding() {
    let f = &UselessLateStaticBinding;
    assert_fixes(
        f,
        "<?php final class A { function b() { return static::C . static::d(); } }",
        "<?php final class A { function b() { return self::C . self::d(); } }",
    );
    assert_keeps(f, "<?php class A { function b() { return static::C; } }");
    assert_keeps(
        f,
        "<?php final class A { function b() { return new class { function c() { return static::D; } }; } }",
    );
    assert_keeps(
        f,
        "<?php final class A { function b(): static { return new static; } }",
    );
}
