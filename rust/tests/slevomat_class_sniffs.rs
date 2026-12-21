//! Cases of the Slevomat sniffs for classes, comments and attributes, also
//! where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    AnnotationName, DisallowAttributesJoining, EmptyComment, ModernClassNameReference,
    ParentCallSpacing, RequireMultiLineMethodSignature, RequireSelfReference,
    RequireTrailingCommaInArrayShape, SlevomatTraitUseDeclaration, TraitUseOrder,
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
fn empty_comment() {
    let f = &EmptyComment;
    assert_fixes(f, "<?php\na(); //\nb();", "<?php\na();\nb();");
    assert_fixes(f, "<?php\na();\n/**\n *\n */\nb();", "<?php\na();\nb();");
    assert_fixes(f, "<?php\na();\n\n#\n\nb();", "<?php\na();\n\nb();");
    assert_keeps(f, "<?php\n// a\n//\n//\n// b\nc(); /* - */");
    assert_fixes(f, "<?php\n// a\n//\nb();", "<?php\n// a\nb();");
}

#[test]
fn empty_comment_keeps_tokens_apart() {
    let f = &EmptyComment;
    assert_fixes(f, "<?php new/**/A;", "<?php new A;");
    assert_fixes(f, "<?php $a +/**/+$b;", "<?php $a + +$b;");
    assert_fixes(f, "<?php a(/**/);", "<?php a();");
    assert_fixes(f, "<?php /**/a();", "<?php a();");
}

#[test]
fn annotation_name() {
    let f = &AnnotationName;
    assert_fixes(
        f,
        "<?php /** @Return int @psalm-Pure\n * @DataProvider a */",
        "<?php /** @return int @psalm-pure\n * @dataProvider a */",
    );
    assert_fixes(
        f,
        "<?php /** {@inheritdoc} */",
        "<?php /** {@inheritDoc} */",
    );
    assert_fixes(
        f,
        "<?php /** @PHPStan-Param int $a */",
        "<?php /** @phpstan-param int $a */",
    );
    assert_keeps(f, "<?php /** @Foo */ // @Return");
    assert_keeps(f, "<?php use A\\Test; /** @Test */");
    assert_keeps(f, "<?php namespace A; /** @Test */");
}

#[test]
fn trait_use_declaration() {
    let f = &SlevomatTraitUseDeclaration;
    assert_fixes(
        f,
        "<?php class A\n{\n\tuse B, \\C\\D,\n\t\tE;\n}",
        "<?php class A\n{\n\tuse B;\n\tuse \\C\\D;\n\tuse E;\n}",
    );
    assert_keeps(f, "<?php use A, B; class A { use B, C { a as b; } use D; }");
    assert_keeps(f, "<?php class A { use B, // why\n C; }");
}

#[test]
fn trait_use_order() {
    let f = &TraitUseOrder;
    assert_fixes(
        f,
        "<?php class A {\n    use C, \\B;\n    use A;\n}",
        "<?php class A {\n    use A;\n    use \\B, C;\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    // b\n    use B { a as b; }\n    use A;\n}",
        "<?php class A {\n    use A;\n    // b\n\tuse B { a as b; }\n}",
    );
    assert_keeps(
        f,
        "<?php class A { use a, B; function b() { return function () use ($b, $a) {}; } }",
    );
}

#[test]
fn require_multi_line_method_signature() {
    let f = &RequireMultiLineMethodSignature;
    let name = "a".repeat(90);
    assert_fixes(
        f,
        &format!("<?php\nclass A\n{{\n\tfunction {name}($a, #[B(1, 2)] $b = [1, 2]): int {{}}\n}}"),
        &format!(
            "<?php\nclass A\n{{\n\tfunction {name}(\n\t\t$a,\n\t\t#[B(1, 2)] $b = [1, 2]\n\t): int {{}}\n}}"
        ),
    );
    assert_keeps(f, "<?php\nclass A\n{\n    function a($a, $b) {}\n}");
    assert_keeps(
        f,
        &format!("<?php\nfunction {name}($a, $b, $c, $d, $e, $f, $g) {{}}"),
    );
    assert_keeps(
        f,
        &format!("<?php\nclass A\n{{\n    function {name}{name}() {{}}\n}}"),
    );
}

#[test]
fn modern_class_name_reference() {
    let f = &ModernClassNameReference;
    assert_fixes(
        f,
        "<?php final class A extends B { function a() { return [__CLASS__, get_class(), \\get_class($this), get_class( $a ), get_parent_class($this), get_called_class()]; } }",
        "<?php final class A extends B { function a() { return [self::class, self::class, static::class, $a::class, parent::class, static::class]; } }",
    );
    assert_keeps(
        f,
        "<?php class A extends B { function get_class() { $a->get_class(); get_class($a->b); get_parent_class($this); } }",
    );
}

#[test]
fn modern_class_name_reference_needs_a_class() {
    let f = &ModernClassNameReference;
    assert_keeps(
        f,
        "<?php __CLASS__; get_class(); get_class($this); get_called_class(); get_parent_class();",
    );
    assert_keeps(
        f,
        "<?php class A { function a() { return get_parent_class(); } }",
    );
    assert_keeps(
        f,
        "<?php class A { function a() { return get_called_class(...); } }",
    );
    assert_keeps(f, "<?php class A { function a() { $a?->get_class($b); } }");
    assert_fixes(f, "<?php get_class($a);", "<?php $a::class;");
}

#[test]
fn require_self_reference() {
    let f = &RequireSelfReference;
    assert_fixes(
        f,
        "<?php namespace N; use N\\A as C; class A { const B = A::C; function a(?\\N\\A $a): A { return new A(C::b(), \\A::b(), N\\A::b()); } }",
        "<?php namespace N; use N\\A as C; class A { const B = self::C; function a(?self $a): self { return new self(self::b(), \\A::b(), N\\A::b()); } }",
    );
    assert_keeps(
        f,
        "<?php class A { function A() { $a->A(); A(); A; } } A::b();",
    );
    assert_keeps(
        f,
        "<?php class A { function a() { return new class(A::B) extends A { const C = A::C; }; } }",
    );
}

#[test]
fn require_self_reference_keeps_the_meaning() {
    let f = &RequireSelfReference;
    // the self of a trait is the class that uses it
    assert_keeps(f, "<?php trait A { function a() { return A::class; } }");
    assert_keeps(
        f,
        "<?php class A { #[A] function a() { try {} catch (A $a) {} } }",
    );
    assert_keeps(
        f,
        "<?php class A { function a() { function b() { return A::class; } } }",
    );
    assert_fixes(
        f,
        "<?php class A { #[B(A::C)] function a() { return fn () => A::C; } }",
        "<?php class A { #[B(self::C)] function a() { return fn () => self::C; } }",
    );
}

#[test]
fn parent_call_spacing() {
    let f = &ParentCallSpacing;
    assert_fixes(
        f,
        "<?php class A extends B {\n    function a() {\n        $a = 1;\n        // why\n        parent::a(function () {\n            b();\n        });\n        $b = 2; // b\n        parent::b(); // c\n        c();\n    }\n}",
        "<?php class A extends B {\n    function a() {\n        $a = 1;\n\n        // why\n        parent::a(function () {\n            b();\n        });\n\n        $b = 2; // b\n\n        parent::b(); // c\n\n        c();\n    }\n}",
    );
    assert_fixes(
        f,
        "<?php class A extends B {\n    function a() {\n\n        parent::a();\n\n    }\n}",
        "<?php class A extends B {\n    function a() {\n        parent::a();\n    }\n}",
    );
    assert_keeps(
        f,
        "<?php class A extends B {\n    function a() {\n        a();\n        $a = parent::a();\n        b(parent::a());\n        return [parent::a()];\n    }\n}",
    );
    assert_fixes(
        f,
        "<?php class A extends B {\n    function a() {\n        parent::a(); /* a\n        */\n    }\n}",
        "<?php class A extends B {\n    function a() {\n        parent::a(); /* a\n        */\n    }\n}",
    );
}

#[test]
fn disallow_attributes_joining() {
    let f = &DisallowAttributesJoining;
    assert_fixes(
        f,
        "<?php #[A(1, 2), \\B\\C, D([1, 2])] class A {}",
        "<?php #[A(1, 2)] #[\\B\\C] #[D([1, 2])] class A {}",
    );
    assert_keeps(f, "<?php #[A(1, 2),] class A {}");
}

#[test]
fn require_trailing_comma_in_array_shape() {
    let f = &RequireTrailingCommaInArrayShape;
    assert_fixes(
        f,
        "<?php /**\n * @return array{\n *   a: int,\n *   b: array{\n *     c: int\n *   }\n * } text {\n */",
        "<?php /**\n * @return array{\n *   a: int,\n *   b: array{\n *     c: int,\n *   },\n * } text {\n */",
    );
    assert_keeps(
        f,
        "<?php /** @return array{a: int} */ /**\n * @return array{\n * } */ /**\n * @return object{\n *  a: int\n * } */",
    );
}
