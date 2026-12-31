//! Sniffs for declarations, the spaces between class members and control structures.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ClassMemberSpacing, ConstantSpacing, DeclareStatement, DisallowMultiConstantDefinition,
    DisallowMultiPropertyDefinition, DocCommentAlignment, ForLoopDeclaration,
    InlineControlStructure, MethodSpacing, PropertySpacing, SelfMemberReference,
    SlevomatPropertyDeclaration, SpaceAfterNot, SpreadOperatorSpacingAfter,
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
fn one_space_after_not() {
    let f = &SpaceAfterNot::default();
    assert_fixes(
        f,
        "<?php if (!$a && !  $b) {}",
        "<?php if (! $a && ! $b) {}",
    );
    assert_fixes(f, "<?php !\n$a;", "<?php ! $a;");
    assert_keeps(f, "<?php ! $a !== !  /* c */ $b;");
}

#[test]
fn no_space_after_spread() {
    let f = &SpreadOperatorSpacingAfter::default();
    assert_fixes(f, "<?php foo(... $a, ...\n$b);", "<?php foo(...$a, ...$b);");
    assert_keeps(f, "<?php foo(... ); bar(... /* c */ $a);");
}

#[test]
fn for_loop_head() {
    let f = &ForLoopDeclaration::default();
    assert_fixes(
        f,
        "<?php for ( $i = 0 ;$i < 1;  $i++ ) {}",
        "<?php for ($i = 0; $i < 1; $i++) {}",
    );
    assert_fixes(f, "<?php for ( ; ; ) {}", "<?php for (;;) {}");
    assert_fixes(
        f,
        "<?php for (\n    $i = 0;\n    $i < 1;\n    $i++\n) {}",
        "<?php for ($i = 0; $i < 1; $i++) {}",
    );
    assert_keeps(f, "<?php for (; $a;) {}");
    assert_keeps(f, "<?php for ($i = 0; $i < 1; $i++ // c\n) {}");
}

#[test]
fn doc_comment_stars() {
    let f = &DocCommentAlignment;
    assert_fixes(
        f,
        "<?php\nclass A {\n    /**\n    *Text\n      *   @param int $a\n       *\n    */\n    function a() {}\n}",
        "<?php\nclass A {\n    /**\n     * Text\n     * @param int $a\n     *\n     */\n    function a() {}\n}",
    );
    assert_fixes(
        f,
        "<?php\nenum A {\n    /**\n    * Text\n    */\n    case B;\n}",
        "<?php\nenum A {\n    /**\n     * Text\n     */\n    case B;\n}",
    );
    assert_keeps(f, "<?php\na();\n/**\n* @var int $a\n*/\n$a = 1;");
    assert_keeps(f, "<?php\n/**\n *   Text\n   no star\n */\nclass A {}");
}

#[test]
fn self_in_own_class() {
    let f = &SelfMemberReference;
    assert_fixes(
        f,
        "<?php namespace A; class B { function c() { return B::D . \\A\\B::$e . SELF :: F . C :: D; } }",
        "<?php namespace A; class B { function c() { return self::D . self::$e . self::F . C::D; } }",
    );
    assert_fixes(
        f,
        "<?php final class B { function c() { B::d(); } }",
        "<?php final class B { function c() { self::d(); } }",
    );
    // "self" would pass on the class that was called
    assert_keeps(f, "<?php class B { function c() { B::d(); B::$d(); } }");
    assert_keeps(
        f,
        "<?php class B { function c() { $a->B::D; \\B\\C::D; function () { B::D; }; new class { const C = B::D; }; } }",
    );
    assert_keeps(f, "<?php B :: D;");
}

#[test]
fn declare_statement() {
    let f = &DeclareStatement;
    assert_fixes(
        f,
        "<?php declare ( Strict_Types = 1 ) ;",
        "<?php declare(strict_types=1);",
    );
    assert_fixes(
        f,
        "<?php\ndeclare(ticks=1)\n{ a(); }",
        "<?php\ndeclare(ticks=1) {\na();\n}",
    );
    assert_fixes(
        f,
        "<?php\ndeclare(ticks=1) {\n    a(); // b\n  }",
        "<?php\ndeclare(ticks=1) {\n    a(); // b\n}",
    );
    assert_fixes(
        f,
        "<?php declare(ticks=1)\n\n?>",
        "<?php declare(ticks=1) ?>",
    );
    assert_keeps(f, "<?php declare(strict_types=1);");
}

#[test]
fn inline_control_structure() {
    let f = &InlineControlStructure::default();
    assert_fixes(
        f,
        "<?php\n    if ($a) b();\n    elseif ($c) d();\n    else e();\n",
        "<?php\n    if ($a) { b();\n    } elseif ($c) { d();\n    } else { e();\n    }\n",
    );
    assert_fixes(
        f,
        "<?php\nforeach ($a as $b)\n    if ($b) c(); // d\ne();",
        "<?php\nforeach ($a as $b) {\n    if ($b) { c(); // d\n    }\n}\ne();",
    );
    assert_fixes(
        f,
        "<?php\ndo a(); while ($b);",
        "<?php\ndo { a();\n} while ($b);",
    );
    assert_fixes(f, "<?php if ($a) b() ?>", "<?php if ($a) { b(); } ?>");
    // the statement ends with the ";" behind the last brace
    assert_fixes(
        f,
        "<?php\nif ($a) $b = match ($c) { 1 => new class {} };\nelse d();",
        "<?php\nif ($a) { $b = match ($c) { 1 => new class {} };\n} else { d();\n}",
    );
    assert_fixes(
        f,
        "<?php\nif ($a) while ($b): c(); endwhile;\nelse d();",
        "<?php\nif ($a) { while ($b): c(); endwhile;\n} else { d();\n}",
    );
    assert_keeps(f, "<?php if ($a): b(); else: c(); endif; while (d());");
    assert_keeps(f, "<?php if ($a) { b(); } else if ($c) { d(); }");
    assert_keeps(f, "<?php if ($a) ?> <?php b();");
}

#[test]
fn lines_after_constants() {
    let f = &ConstantSpacing;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    const A = 1;\n\n\n    const B = 2;\n    /** c */\n    const C = 3;\n\n\n    function d() {}\n}",
        "<?php\nclass A\n{\n    const A = 1;\n\n    const B = 2;\n\n    /** c */\n    const C = 3;\n\n\n    function d() {}\n}",
    );
    assert_keeps(
        f,
        "<?php\nclass A\n{\n    const A = 1;\n    const B = 2; // c\n\n    #[D]\n    const C = 3;\n}\n\n\nconst D = 1;\n\n\nconst E = 1;",
    );
}

#[test]
fn lines_after_properties() {
    let f = &PropertySpacing;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    public $a;\n\n\n    public int $b { get => 1; }\n    // c\n    public $c;\n\n\n    function d() {}\n}",
        "<?php\nclass A\n{\n    public $a;\n\n    public int $b { get => 1; }\n\n    // c\n    public $c;\n\n\n    function d() {}\n}",
    );
    assert_keeps(
        f,
        "<?php\nclass A\n{\n    public $a;\n    public $b;\n\n    public $c;\n}",
    );
}

#[test]
fn lines_between_methods() {
    let f = &MethodSpacing;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    function a() {}\n    /** b */\n    #[C]\n    function b() {}\n    #[C]\n    #[D]\n    function c();\n\n\n\n    function d();\n}",
        "<?php\nclass A\n{\n    function a() {}\n    /** b */\n    #[C]\n    function b() {}\n\n    #[C]\n    #[D]\n    function c();\n\n    function d();\n}",
    );
    // PHP_CodeSniffer indents what it adds with tabs
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    function a() {} function b() {}\n}",
        "<?php\nclass A\n{\n    function a() {}\n\n\tfunction b() {}\n}",
    );
    assert_keeps(
        f,
        "<?php\nclass A\n{\n    function a() {}\n    // c\n    function b() {}\n    const C = 1;\n    function d() {}\n}",
    );
}

#[test]
fn lines_between_kinds_of_members() {
    let f = &ClassMemberSpacing;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    use B;\n    const C = 1; // c\n    const D = 1;\n\n\n    /** e */\n    #[F]\n    public $e;\n    function f() {}\n}",
        "<?php\nclass A\n{\n    use B;\n\n    const C = 1; // c\n    const D = 1;\n\n    /** e */\n    #[F]\n    public $e;\n\n    function f() {}\n}",
    );
    assert_fixes(
        f,
        "<?php\nenum A\n{\n    case B; // b\n    const C = 1;\n}",
        "<?php\nenum A\n{\n    case B; // b\n\n    const C = 1;\n}",
    );
}

#[test]
fn one_constant_per_definition() {
    let f = &DisallowMultiConstantDefinition;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    /** b */\n    final public const int  B = 1, C = [2, 3];\n}",
        "<?php\nclass A\n{\n    /** b */\n    final public const int  B = 1;\n    /** b */\n    final public const int C = [2, 3];\n}",
    );
    // the code in front of the first one is not repeated
    assert_fixes(
        f,
        "<?php\nclass A { const B = 1, C = 2; }",
        "<?php\nclass A { const B = 1;\nconst C = 2; }",
    );
    assert_keeps(f, "<?php use const A, B; const C = [1, 2];");
}

#[test]
fn one_property_per_definition() {
    let f = &DisallowMultiPropertyDefinition;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    public ?int $a = 1, $b = array(1, 2) ;\n}",
        "<?php\nclass A\n{\n    public ?int $a = 1;\n\tpublic ?int $b = array(1, 2);\n}",
    );
    assert_fixes(
        f,
        "<?php\nclass A { public $a, $b; }",
        "<?php\nclass A { public $a;\npublic $b; }",
    );
    assert_keeps(
        f,
        "<?php class A { public $a = [1, 2]; function b($a, $b) { static $c, $d; } }",
    );
}

#[test]
fn property_declaration() {
    let f = &SlevomatPropertyDeclaration;
    assert_fixes(
        f,
        "<?php class A { static public ?  int  $a; readonly private(set) protected A|B$b; }",
        "<?php class A { public static ?int $a; protected private(set) readonly A|B $b; }",
    );
    assert_keeps(
        f,
        "<?php class A { public  $a; function __construct(readonly  public int  $b) {} }",
    );
}

/// PHP lexes "/**a */" as a plain comment, PHP_CodeSniffer as a doc comment.
#[test]
fn doc_comment_without_space() {
    assert_fixes(
        &DisallowMultiPropertyDefinition,
        "<?php\nclass A {\n/**a */\npublic $b, $c;\n}",
        "<?php\nclass A {\n/**a */\npublic $b;\n/**a */\npublic $c;\n}",
    );
    assert_fixes(
        &ClassMemberSpacing,
        "<?php\nclass A {\nuse B;\n/**a */\npublic $c;\n}",
        "<?php\nclass A {\nuse B;\n\n/**a */\npublic $c;\n}",
    );
}

/// Slevomat goes on behind the first variable after a class.
#[test]
fn first_property_of_the_next_class() {
    assert_keeps(
        &PropertySpacing,
        "<?php\nclass A {\n    public $a;\n}\nclass B {\n    public $b;\n    /** c */\n    public $c;\n}",
    );
}
