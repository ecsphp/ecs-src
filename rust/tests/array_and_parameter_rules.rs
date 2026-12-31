//! Cases of the rules about arrays, attributes, conditions and parameters, also
//! where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    AlphabeticallySortedByKeys, ClassKeywordOrder, DisallowContinueWithoutIntegerOperandInSwitch,
    DisallowMultipleAttributesPerLine, InlineDocCommentDeclaration,
    NativeFunctionTypeDeclarationCasing, NoUselessConcatOperator, PhpdocTypesNoDuplicates,
    RequireAttributeAfterDocComment, RequireNullSafeObjectOperator, RequireShortTernaryOperator,
    SimplifiedIfReturn, UselessParameterDefaultValue, VisibilityRequired,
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
fn alphabetically_sorted_by_keys() {
    let f = &AlphabeticallySortedByKeys;
    assert_fixes(
        f,
        "<?php\n$a = [\n\t'c10' => 1,\n\t// b\n\t'C9' => 2,\n\t'a' => [\n\t\t'z' => 1,\n\t\t'y' => 2\n\t]\n];",
        "<?php\n$a = [\n\t'a' => [\n\t\t'y' => 2,\n\t\t'z' => 1,\n\t],\n\t// b\n\t'C9' => 2,\n\t'c10' => 1,\n];",
    );
    // blink leaves out the comma after "b(2, 3)"
    assert_fixes(
        f,
        "<?php\n$a = [\n'c' => 1,\n'b' => b(2, 3)\n];",
        "<?php\n$a = [\n'b' => b(2, 3),\n'c' => 1,\n];",
    );
    assert_keeps(f, "<?php $a = ['b' => 1, 'a' => 2];");
    assert_keeps(f, "<?php\n$a = [\n'b' => 1,\n2,\n];");
    assert_keeps(f, "<?php\n$a = [\n'b' => 1,\n...$c,\n'a' => 2,\n];");
    assert_keeps(
        f,
        "<?php\n$a = function () { return [\n'b' => 1,\n'a' => 2,\n]; };",
    );
}

#[test]
fn class_keyword_order() {
    let f = &ClassKeywordOrder;
    assert_fixes(
        f,
        "<?php readonly Final class A {}",
        "<?php final readonly class A {}",
    );
    assert_keeps(f, "<?php abstract readonly class A {}");
    assert_keeps(f, "<?php $a = new readonly class {};");
}

#[test]
fn continue_in_switch() {
    let f = &DisallowContinueWithoutIntegerOperandInSwitch;
    assert_fixes(
        f,
        "<?php switch ($a) { case 1: if ($b) continue; continue; }",
        "<?php switch ($a) { case 1: if ($b) break; break; }",
    );
    assert_keeps(
        f,
        "<?php switch ($a) { case 1: foreach ($b as $c) { continue; } continue 2; }",
    );
    assert_keeps(f, "<?php while ($a) { switch ($b) {} continue; }");
}

#[test]
fn multiple_attributes_per_line() {
    let f = &DisallowMultipleAttributesPerLine;
    assert_fixes(
        f,
        "<?php\n    #[A] #[B(1)] #[C]\n    class D {}",
        "<?php\n    #[A]\n\t#[B(1)]\n\t#[C]\n    class D {}",
    );
    assert_keeps(f, "<?php\n#[A, B]\nclass D {}");
}

#[test]
fn attribute_after_doc_comment() {
    let f = &RequireAttributeAfterDocComment;
    assert_fixes(
        f,
        "<?php\n\n#[A]\n#[B]\n/**\n * c\n */\nclass D {}",
        "<?php\n\n/**\n * c\n */\n#[A]\n#[B]\nclass D {}",
    );
    assert_keeps(f, "<?php\n\n/** c */\n#[A]\nclass D {}");
    assert_keeps(f, "<?php\n\n#[A] /** c */\nclass D {}");
}

#[test]
fn inline_doc_comment_declaration() {
    let f = &InlineDocCommentDeclaration;
    assert_fixes(
        f,
        "<?php /* @var $a int */ $a = 1;",
        "<?php /** @var int $a */ $a = 1;",
    );
    assert_keeps(f, "<?php class A { /* @var int */ private $a; }");
    assert_keeps(f, "<?php /** @var int $a some text */ $a = 1;");
    assert_keeps(f, "<?php // @var $a int\n$a = 1;");
    // only a tag on the first line counts
    assert_keeps(f, "<?php\n/*\n    @var int $a */\n$a = 1;\n");
}

#[test]
fn native_function_type_declaration_casing() {
    let f = &NativeFunctionTypeDeclarationCasing;
    assert_fixes(
        f,
        "<?php function a(INT $a, ?String $b): Void {}",
        "<?php function a(int $a, ?string $b): void {}",
    );
    assert_fixes(
        f,
        "<?php class A { private INT $a; }",
        "<?php class A { private int $a; }",
    );
    assert_keeps(f, "<?php function a($a = STRING) {}");
}

#[test]
fn no_useless_concat_operator() {
    let f = &NoUselessConcatOperator::default();
    assert_fixes(
        f,
        "<?php $a = 'a' . 'b' . 'c' . \"d\" . \"e\";",
        "<?php $a = 'abc' . \"de\";",
    );
    assert_keeps(f, "<?php $a = 'a'\n    . 'b';");
    assert_keeps(f, "<?php $a = \"$a\" . \"b\";");
    // the escape would go on
    assert_keeps(
        f,
        r#"<?php $a = "\1" . "2"; $a = "\x1" . "a"; $a = "\u" . "{61}";"#,
    );
    assert_fixes(f, r#"<?php $a = "\123" . "4";"#, r#"<?php $a = "\1234";"#);
}

#[test]
fn phpdoc_types_no_duplicates() {
    let f = &PhpdocTypesNoDuplicates;
    assert_fixes(
        f,
        "<?php /** @param int|string|int|array<a|b|a> $a */",
        "<?php /** @param int|string|array<a|b> $a */",
    );
    assert_fixes(
        f,
        "<?php /** @return (a&b)|(b&a) */",
        "<?php /** @return (a&b) */",
    );
    assert_keeps(f, "<?php /** @param int|INT $a int|int */");
}

#[test]
fn null_safe_object_operator() {
    let f = &RequireNullSafeObjectOperator;
    assert_fixes(
        f,
        "<?php $a = $b !== null ? $b->c() : null;",
        "<?php $a = $b?->c();",
    );
    assert_fixes(
        f,
        "<?php $a = null === $b->c ? null : $b->c->d;",
        "<?php $a = $b->c?->d;",
    );
    assert_fixes(
        f,
        "<?php $a = $b !== null ? $b->c : 1;",
        "<?php $a = $b?->c ?? 1;",
    );
    assert_fixes(
        f,
        "<?php $a = $b !== null && $b->c !== null;",
        "<?php $a = $b?->c !== null;",
    );
    assert_keeps(f, "<?php $a = $b !== null ? $c->d : null;");
    assert_keeps(f, "<?php $a = $b !== null && $b->c;");
    assert_keeps(f, "<?php $a = $b === null ? 1 : $b->c;");
    assert_keeps(f, "<?php $a = $b !== null && $b->c() === null;");
    assert_keeps(f, "<?php $a = $b === null || $b->c() !== null;");
    assert_keeps(f, "<?php $a = null !== $b && $b->c === null;");
    assert_keeps(f, "<?php $a = $b !== null && $b->c() === null ? 1 : 2;");
    assert_fixes(
        f,
        "<?php $a = $b === null || $b->c() === null;",
        "<?php $a = $b?->c() === null;",
    );
}

#[test]
fn short_ternary_operator() {
    let f = &RequireShortTernaryOperator;
    assert_fixes(f, "<?php $a = $b ? $b : 1;", "<?php $a = $b ?: 1;");
    assert_fixes(f, "<?php $a = !$b ? 1 : $b;", "<?php $a = $b ?: 1;");
    assert_keeps(f, "<?php $a = $b ? $c : 1;");
    assert_keeps(f, "<?php $a = !$b ? 1 : $b . $c;");
}

#[test]
fn simplified_if_return() {
    let f = &SimplifiedIfReturn;
    assert_fixes(
        f,
        "<?php if ($a) { return true; } return false;",
        "<?php return (bool) ($a);",
    );
    assert_fixes(
        f,
        "<?php if ($a) return false; return true;",
        "<?php return ! ($a);",
    );
    assert_keeps(f, "<?php if ($a) { return true; } return true;");
    assert_keeps(
        f,
        "<?php if ($a) { b(); } elseif ($c) { return true; } return false;",
    );
}

#[test]
fn useless_parameter_default_value() {
    let f = &UselessParameterDefaultValue;
    assert_fixes(
        f,
        "<?php function a($a = 1, ?int $b = null, int $c = null, $d, $e = 2) {}",
        "<?php function a($a, ?int $b, int $c = null, $d, $e = 2) {}",
    );
    assert_keeps(f, "<?php function a($a = 1, ...$b) {}");
}

#[test]
fn visibility_required() {
    assert_fixes(
        &VisibilityRequired,
        "<?php class A { var $a; static function b() {} }",
        "<?php class A { public $a; public static function b() {} }",
    );
}
