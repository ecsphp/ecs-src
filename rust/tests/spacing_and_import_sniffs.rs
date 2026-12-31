//! Cases of the rules about spaces, imports and namespaces, also where they
//! differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ArrayAccess, BackedEnumTypeSpacing, BooleanOperatorPlacementSniff, CastSpacingSniff,
    EnumCaseSpacing, GotoTargetSpacingSniff, ImportStatementSniff, IncrementDecrementSpacingSniff,
    NullableTypeDeclarationSniff, ScopeKeywordSpacingSniff, SingleBlankLineBeforeNamespace,
    SlevomatNamespaceDeclaration, SquizInlineComment, UseDeclarationSniff,
    UseDoesNotStartWithBackslash, UselessAlias,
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
fn cast_spacing() {
    let f = &CastSpacingSniff;
    assert_fixes(f, "<?php $a = ( int ) $b;", "<?php $a = (int) $b;");
    assert_keeps(f, "<?php $a = ( FOO );");
}

#[test]
fn goto_target_spacing() {
    let f = &GotoTargetSpacingSniff;
    assert_fixes(f, "<?php end : foo();", "<?php end: foo();");
    assert_keeps(f, "<?php switch ($a) { case B : foo(); }");
    assert_keeps(f, "<?php $a = $b ? C : D;");
    assert_keeps(f, "<?php foo(a : 1);");
    assert_keeps(f, "<?php enum A : string {}");
}

#[test]
fn increment_decrement_spacing() {
    let f = &IncrementDecrementSpacingSniff;
    assert_fixes(f, "<?php $a ++; -- $b;", "<?php $a++; --$b;");
    assert_fixes(f, "<?php $a[1] --;", "<?php $a[1]--;");
    assert_keeps(f, "<?php $a /* b */ ++;");
}

#[test]
fn nullable_type_declaration() {
    let f = &NullableTypeDeclarationSniff;
    assert_fixes(
        f,
        "<?php function a(? int $a): ? \\B {}",
        "<?php function a(?int $a): ?\\B {}",
    );
    assert_keeps(f, "<?php $a = $b ? C : D;");
}

#[test]
fn scope_keyword_spacing() {
    let f = &ScopeKeywordSpacingSniff;
    assert_fixes(
        f,
        "<?php class A { public  static\n function b() {} }",
        "<?php class A { public static function b() {} }",
    );
    assert_fixes(f, "<?php static  $a;", "<?php static $a;");
    assert_keeps(f, "<?php class A { function b(): ?static {} }");
    assert_keeps(f, "<?php $a = new static; static::b();");
    assert_keeps(f, "<?php class A { use B { c as protected; } }");
    assert_keeps(f, "<?php class A { public\n        $a,\n        $b; }");
}

#[test]
fn boolean_operator_placement() {
    let f = &BooleanOperatorPlacementSniff::default();
    assert_fixes(
        f,
        "<?php\nif (\n    $a\n    && $b ||\n    $c && $d\n) {}",
        "<?php\nif (\n    $a\n    && $b\n    || $c\n    && $d\n) {}",
    );
    assert_fixes(
        f,
        "<?php\nif (\n    $a &&\n    $b\n    || $c\n) {}",
        "<?php\nif (\n    $a &&\n    $b ||\n    $c\n) {}",
    );
    assert_keeps(f, "<?php if ($a && $b || $c) {}");
    assert_keeps(f, "<?php\nif (\n    $a && $b\n    || $c\n) {}");
    // the "||" would become a part of the comment
    assert_keeps(f, "<?php\nif (\n    $a &&\n    $b // c\n    || $d\n) {}");
}

#[test]
fn inline_comment() {
    let f = &SquizInlineComment;
    assert_fixes(f, "<?php\n# a\nb();", "<?php\n// a\nb();");
    assert_fixes(f, "<?php\n//a\n//   b\nc();", "<?php\n// a\n// b\nc();");
    assert_fixes(f, "<?php\n// a\n\nb();", "<?php\n// a\nb();");
    assert_fixes(f, "<?php\na();\n//\nb();", "<?php\na();\nb();");
    assert_keeps(f, "<?php\na(); // b\n\nc();");
    assert_keeps(f, "<?php\n// a\n\n/** b */\nc();");
    assert_keeps(f, "<?php\n#[A]\nclass B {}");
}

#[test]
fn array_access() {
    let f = &ArrayAccess;
    assert_fixes(f, "<?php $a [0]  [1] = 2;", "<?php $a[0][1] = 2;");
    assert_keeps(f, "<?php foreach ($a as [$b]) {}");
}

#[test]
fn backed_enum_type_spacing() {
    let f = &BackedEnumTypeSpacing::default();
    assert_fixes(f, "<?php enum A :string {}", "<?php enum A: string {}");
    assert_fixes(f, "<?php enum A\n:  int {}", "<?php enum A: int {}");
    assert_keeps(f, "<?php enum A { const B = C ? D : E; }");
}

#[test]
fn enum_case_spacing() {
    let f = &EnumCaseSpacing;
    assert_fixes(
        f,
        "<?php\nenum A {\n    case B;\n\n\n    case C;\n    /** d */\n    case D;\n}",
        "<?php\nenum A {\n    case B;\n\n    case C;\n\n    /** d */\n    case D;\n}",
    );
    assert_keeps(
        f,
        "<?php\nenum A {\n    case B;\n    case C;\n    public function d() {}\n}",
    );
}

#[test]
fn imports_without_leading_backslash() {
    let rules: [&dyn Fixer; 2] = [&ImportStatementSniff, &UseDoesNotStartWithBackslash];
    for f in rules {
        assert_fixes(
            f,
            "<?php use \\A; use function \\b;",
            "<?php use A; use function b;",
        );
        assert_keeps(f, "<?php class A { use \\B; }");
    }
}

#[test]
fn use_declaration() {
    let f = &UseDeclarationSniff;
    assert_fixes(
        f,
        "<?php\nuse A, B\\C;\n\n\nd();",
        "<?php\nuse A;\nuse B\\C;\n\nd();",
    );
    assert_fixes(
        f,
        "<?php\nuse A\\{B, C as D, function e,};\nf();",
        "<?php\nuse A\\B;\nuse A\\C as D;\nuse function A\\e;\n\nf();",
    );
    // blink imports the class b there
    assert_fixes(
        f,
        "<?php\nuse FUNCTION a, b;\n\nc();",
        "<?php\nuse FUNCTION a;\nuse FUNCTION b;\n\nc();",
    );
    assert_keeps(f, "<?php\nclass A { use B, C; }\n");
    assert_keeps(f, "<?php\n$a = function () use ($b, $c) {};\n");
}

#[test]
fn useless_alias() {
    let f = &UselessAlias;
    assert_fixes(
        f,
        "<?php use A\\B as B; use C as c;",
        "<?php use A\\B; use C as c;",
    );
    assert_keeps(f, "<?php use A\\B as C; use D\\{E as E};");
}

#[test]
fn single_blank_line_before_namespace() {
    let f = &SingleBlankLineBeforeNamespace;
    assert_fixes(
        f,
        "<?php\n/* a */\n\n\nnamespace A;",
        "<?php\n/* a */\n\nnamespace A;",
    );
    assert_fixes(f, "<?php namespace A;", "<?php\n\nnamespace A;");
    assert_keeps(f, "<?php\n$a =\nnamespace\\b();");
}

#[test]
fn slevomat_namespace_declaration() {
    let f = &SlevomatNamespaceDeclaration;
    assert_fixes(f, "<?php namespace  A\\B ;", "<?php namespace A\\B;");
    assert_fixes(
        f,
        "<?php\nnamespace A {\nfoo();\n}\n",
        "<?php\nnamespace A;\nfoo();\n\n",
    );
    assert_keeps(f, "<?php namespace { foo(); }");
    assert_keeps(f, "<?php namespace  \\foo();");
}
