//! Port of blink's rule tests for the fixers ported so far.

use ecs_rust::config::default_fixers;
use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ArrayPush, BlankLineAfterOpeningTag, ClassAttributesSeparation, CombineNestedDirname,
    ConstantCase, ControlStructureBraces, DeclareStrictTypes, DoctrineAnnotationArrayAssignment,
    DoctrineAnnotationBraces, DoctrineAnnotationIndentation, DoctrineAnnotationSpaces, Elseif,
    EmptyLoopCondition, FullOpeningTag, FunctionToConstant, ImplodeCall, IsNull,
    LambdaNotUsedImport, LinebreakAfterOpeningTag, LowercaseCast, LowercaseKeywords,
    LowercaseStaticReference, MagicConstantCasing, MagicMethodCasing, MbStrFunctions,
    MultilinePromotedProperties, MultilineWhitespaceBeforeSemicolons, NoLeadingNamespaceWhitespace,
    NoSinglelineWhitespaceBeforeSemicolons, NoSuperfluousElseif, NoTrailingWhitespace,
    NoTrailingWhitespaceInString, NoUnreachableDefaultArgumentValue, NoUnsetOnProperty,
    NoUselessElse, NoUselessPrintf, NoUselessReturn, NoUselessSprintf, NoWhitespaceInBlankLine,
    NonPrintableCharacter, NumericLiteralSeparator, ObjectOperatorWithoutWhitespace, OrderedTypes,
    PhpUnitDataProviderName, PhpUnitMethodCasing, PhpdocReadonlyClassCommentToKeyword,
    PhpdocTagType, RegularCallableCall, RemoveDeadParam, RemoveDeadVarThis,
    SemicolonAfterInstruction, ShortScalarCast, SimpleToComplexStringVariable,
    SimplifiedNullReturn, SingleBlankLineAtEof, SingleImportPerStatement, StandardizeNotEquals,
    StrictParam, StringImplicitBackslashes, YieldFromArrayToYields, all,
};
use ecs_rust::runner::fix_source;
use ecs_rust::stream::Stream;

fn apply(f: &dyn Fixer, src: &str) -> (String, bool) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    (String::from_utf8(s.render()).unwrap(), changed)
}

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let (got, changed) = apply(f, src);
    assert!(changed, "{} did not change {src:?}", f.name());
    assert_eq!(got, want, "{}", f.name());
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    let (got, changed) = apply(f, src);
    assert!(
        !changed && got == src,
        "{} changed {src:?} to {got:?}",
        f.name()
    );
}

#[test]
fn lowercase_keywords() {
    let f = &LowercaseKeywords;
    assert_fixes(
        f,
        "<?php FUNCTION foo() { RETURN 1; }",
        "<?php function foo() { return 1; }",
    );
    assert_keeps(f, "<?php enum E { case Default; case Match = 1; }");
    assert_keeps(
        f,
        "<?php class A {\n    public const string ARRAY = 'x';\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    public const int PUBLIC = Modifiers::PUBLIC;\n}",
        "<?php class A {\n    public const int public = Modifiers::PUBLIC;\n}",
    );
    assert_keeps(
        f,
        "<?php class A {\n    public const int PUBLIC = Modifiers::STATIC;\n}",
    );
    assert_fixes(
        f,
        "<?php\nCLASS A {\n    USE T { foo AS PROTECTED NEW; LIST AS PRIVATE; }\n    CONST A = 1, NEW = 2;\n    CONST PUBLIC = B::PUBLIC;\n    CONST STRING DEFAULT = 'x';\n    PUBLIC FUNCTION &LIST() { RETURN [NEW STATIC, STATIC::X]; }\n}\n",
        "<?php\nclass A {\n    use T { foo as protected NEW; LIST as private; }\n    const A = 1, NEW = 2;\n    const public = B::PUBLIC;\n    const STRING DEFAULT = 'x';\n    public function &LIST() { return [new static, static::X]; }\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nUSE FUNCTION Foo\\bar;\nSWITCH ($a) { DEFAULT: BREAK; }\nIF ($a): ECHO 1; ELSE: ECHO 2; ENDIF;\n",
        "<?php\nuse function Foo\\bar;\nswitch ($a) { default: break; }\nif ($a): echo 1; else: echo 2; endif;\n",
    );
    assert_fixes(
        f,
        "<?php\nfunction g() {\n    YIELD  FROM g();\n}\n",
        "<?php\nfunction g() {\n    yield  from g();\n}\n",
    );
}

#[test]
fn no_trailing_whitespace() {
    let f = &NoTrailingWhitespace;
    assert_fixes(
        f,
        "<?php $x = 1;   \n$y = 2;\t\n",
        "<?php $x = 1;\n$y = 2;\n",
    );
    assert_keeps(f, "<?php $x = 1;\n");
    // only the part before a token's first line break is trimmed
    assert_fixes(
        f,
        "<?php\nfunction f()\n{\n    $a = 1; \n        \n    $b = 2;\n}\n",
        "<?php\nfunction f()\n{\n    $a = 1;\n        \n    $b = 2;\n}\n",
    );
    assert_fixes(f, "<?php $x = 1;  ", "<?php $x = 1;");
    assert_fixes(
        f,
        "<?php $x = 1; \r\n$y = 2;\t\r$z = 3;\n",
        "<?php $x = 1;\r\n$y = 2;\r$z = 3;\n",
    );
}

#[test]
fn single_blank_line_at_eof() {
    let f = &SingleBlankLineAtEof;
    assert_fixes(f, "<?php echo 1;\n\n\n", "<?php echo 1;\n");
    assert_fixes(f, "<?php echo 1;", "<?php echo 1;\n");
    assert_keeps(f, "<?php echo 1;\n");
    assert_keeps(f, "<?php echo 1; ?>\n</html>");
    assert_keeps(f, "<?php echo 1; ?>");
}

#[test]
fn shell_exec_command_is_left_alone() {
    let cmd = "<?php\n\n$a = `echo STRLEN(1) TRUE a=b ECHO \"x\"   \n  next`;\n";
    for f in default_fixers() {
        assert_keeps(f.as_ref(), cmd);
    }
}

#[test]
fn all_rules_run_in_priority_order() {
    let (after, applied) = fix_source(
        &default_fixers(),
        b"<?php\nIF ($a) {   \n    RETURN 1;\n}\n\n\n",
    );
    assert_eq!(
        String::from_utf8(after).unwrap(),
        "<?php\n\nif ($a) {\n    return 1;\n}\n"
    );
    assert_eq!(
        applied,
        [
            r"PhpCsFixer\Fixer\PhpTag\BlankLineAfterOpeningTagFixer",
            r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseKeywordSniff",
            r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff",
            r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff",
        ]
    );
}

#[test]
fn constant_case() {
    let f = &ConstantCase::default();
    assert_fixes(
        f,
        "<?php $a = TRUE; $b = NULL; $c = False;",
        "<?php $a = true; $b = null; $c = false;",
    );
    assert_keeps(f, "<?php $x->TRUE;");
    assert_keeps(f, "<?php echo A::NULL");
    assert_fixes(
        &ConstantCase { upper: true },
        "<?php $a = true; $b = Null;",
        "<?php $a = TRUE; $b = NULL;",
    );
}

/// (input, lower, upper); expected output comes from the PHP engine.
#[test]
fn constant_case_names() {
    let cases = [
        (
            "$a = TRUE; $b = NULL; $c = False;",
            "$a = true; $b = null; $c = false;",
            "$a = TRUE; $b = NULL; $c = FALSE;",
        ),
        ("const NULL = 1;", "const NULL = 1;", "const NULL = 1;"),
        (
            "const TRUE = 1, FALSE = 2;",
            "const TRUE = 1, FALSE = 2;",
            "const TRUE = 1, FALSE = 2;",
        ),
        (
            "class A { const NULL = 1; }",
            "class A { const NULL = 1; }",
            "class A { const NULL = 1; }",
        ),
        (
            "class A { const string NULL = 'n'; }",
            "class A { const string NULL = 'n'; }",
            "class A { const string NULL = 'n'; }",
        ),
        (
            "class A { public const int|string TRUE = 1; }",
            "class A { public const int|string TRUE = 1; }",
            "class A { public const int|string TRUE = 1; }",
        ),
        (
            "class A { const NULL /* c */ = 1; }",
            "class A { const NULL /* c */ = 1; }",
            "class A { const NULL /* c */ = 1; }",
        ),
        ("echo A::NULL;", "echo A::NULL;", "echo A::NULL;"),
        (
            "echo A:: /* c */ NULL;",
            "echo A:: /* c */ NULL;",
            "echo A:: /* c */ NULL;",
        ),
        ("echo $a->TRUE;", "echo $a->TRUE;", "echo $a->TRUE;"),
        ("echo $a?->TRUE;", "echo $a?->TRUE;", "echo $a?->TRUE;"),
        (
            "echo $a -> /* c */ TRUE;",
            "echo $a -> /* c */ TRUE;",
            "echo $a -> /* c */ TRUE;",
        ),
        ("new NULL;", "new NULL;", "new NULL;"),
        ("new Null();", "new Null();", "new Null();"),
        (
            "new /* c */ Null();",
            "new /* c */ Null();",
            "new /* c */ Null();",
        ),
        (
            "class A extends False {}",
            "class A extends False {}",
            "class A extends False {}",
        ),
        (
            "class A implements True {}",
            "class A implements True {}",
            "class A implements True {}",
        ),
        (
            "class A implements B, True {}",
            "class A implements B, true {}",
            "class A implements B, TRUE {}",
        ),
        (
            "interface I extends True {}",
            "interface I extends True {}",
            "interface I extends True {}",
        ),
        (
            "$a instanceof NULL;",
            "$a instanceof NULL;",
            "$a instanceof NULL;",
        ),
        ("namespace Null;", "namespace Null;", "namespace Null;"),
        ("\\NULL;", "\\NULL;", "\\NULL;"),
        ("\\Null\\foo();", "\\Null\\foo();", "\\Null\\foo();"),
        ("Null\\foo();", "Null\\foo();", "Null\\foo();"),
        ("Foo\\TRUE;", "Foo\\TRUE;", "Foo\\TRUE;"),
        ("namespace\\TRUE;", "namespace\\TRUE;", "namespace\\TRUE;"),
        ("NULL::foo();", "NULL::foo();", "NULL::foo();"),
        ("True::BAR;", "True::BAR;", "True::BAR;"),
        (
            "Null /* c */ ::foo();",
            "Null /* c */ ::foo();",
            "Null /* c */ ::foo();",
        ),
        (
            "enum E { case NULL; case True; }",
            "enum E { case NULL; case True; }",
            "enum E { case NULL; case True; }",
        ),
        (
            "enum E: int { case NULL = 1; }",
            "enum E: int { case NULL = 1; }",
            "enum E: int { case NULL = 1; }",
        ),
        (
            "switch ($a) { case NULL: break; }",
            "switch ($a) { case null: break; }",
            "switch ($a) { case NULL: break; }",
        ),
        (
            "switch ($a) { case TRUE: case FALSE; }",
            "switch ($a) { case true: case FALSE; }",
            "switch ($a) { case TRUE: case FALSE; }",
        ),
        (
            "switch ($a) { case NULL /* c */ ; }",
            "switch ($a) { case NULL /* c */ ; }",
            "switch ($a) { case NULL /* c */ ; }",
        ),
        (
            "function f(): NULL {}",
            "function f(): null {}",
            "function f(): NULL {}",
        ),
        (
            "function f(NULL $a) {}",
            "function f(null $a) {}",
            "function f(NULL $a) {}",
        ),
        (
            "function f(?True $a, False|NULL $b = NULL) {}",
            "function f(?true $a, false|null $b = null) {}",
            "function f(?TRUE $a, FALSE|NULL $b = NULL) {}",
        ),
        (
            "$f = fn (): NULL => NULL;",
            "$f = fn (): null => null;",
            "$f = fn (): NULL => NULL;",
        ),
        ("foo(NULL, TRUE);", "foo(null, true);", "foo(NULL, TRUE);"),
        ("foo(NULL: 1);", "foo(NULL: 1);", "foo(NULL: 1);"),
        (
            "$a = [NULL => TRUE];",
            "$a = [null => true];",
            "$a = [NULL => TRUE];",
        ),
        (
            "interface I { function TRUE(); }",
            "interface I { function true(); }",
            "interface I { function TRUE(); }",
        ),
        (
            "function NULL() {}",
            "function null() {}",
            "function NULL() {}",
        ),
        ("NULL();", "null();", "NULL();"),
        ("use Foo\\NULL;", "use Foo\\NULL;", "use Foo\\NULL;"),
        ("use NULL as B;", "use null as B;", "use NULL as B;"),
        ("use Foo as NULL;", "use Foo as null;", "use Foo as NULL;"),
        ("class NULL {}", "class null {}", "class NULL {}"),
        (
            "#[NULL] class A {}",
            "#[null] class A {}",
            "#[NULL] class A {}",
        ),
        ("goto NULL;", "goto null;", "goto NULL;"),
        ("NULL: echo 1;", "null: echo 1;", "NULL: echo 1;"),
        ("\"{$a[NULL]}\";", "\"{$a[null]}\";", "\"{$a[NULL]}\";"),
        (
            "$a = NULL ?? TRUE;",
            "$a = null ?? true;",
            "$a = NULL ?? TRUE;",
        ),
        ("$a == NULL;", "$a == null;", "$a == NULL;"),
        ("NULL === $a;", "null === $a;", "NULL === $a;"),
        (
            "class A { public NULL $x; public ?True $y = FALSE; }",
            "class A { public null $x; public ?true $y = false; }",
            "class A { public NULL $x; public ?TRUE $y = FALSE; }",
        ),
        (
            "class A { public function __construct(private NULL $a = NULL) {} }",
            "class A { public function __construct(private null $a = null) {} }",
            "class A { public function __construct(private NULL $a = NULL) {} }",
        ),
        (
            "const ABC = NULL;",
            "const ABC = null;",
            "const ABC = NULL;",
        ),
        ("foo(1, TRUE: 2);", "foo(1, TRUE: 2);", "foo(1, TRUE: 2);"),
        (
            "foo(a: 1, NULL: 2);",
            "foo(a: 1, NULL: 2);",
            "foo(a: 1, NULL: 2);",
        ),
        (
            "$a = $f ? NULL : TRUE;",
            "$a = $f ? null : true;",
            "$a = $f ? NULL : TRUE;",
        ),
        (
            "$a = foo($f ? NULL : TRUE);",
            "$a = foo($f ? null : true);",
            "$a = foo($f ? NULL : TRUE);",
        ),
        (
            "$a = [$f ? 1 : NULL];",
            "$a = [$f ? 1 : null];",
            "$a = [$f ? 1 : NULL];",
        ),
        (
            "match ($a) { NULL => 1, default => TRUE };",
            "match ($a) { null => 1, default => true };",
            "match ($a) { NULL => 1, default => TRUE };",
        ),
        ("$a = NULL;", "$a = null;", "$a = NULL;"),
        (
            "if ($a = NULL) {}",
            "if ($a = null) {}",
            "if ($a = NULL) {}",
        ),
        ("NULL == TRUE;", "null == true;", "NULL == TRUE;"),
        (
            "new class extends Foo { const TRUE = 1; };",
            "new class extends Foo { const TRUE = 1; };",
            "new class extends Foo { const TRUE = 1; };",
        ),
        (
            "<<<EOT\n{$a[NULL]}\nEOT;",
            "<<<EOT\n{$a[null]}\nEOT;",
            "<<<EOT\n{$a[NULL]}\nEOT;",
        ),
        ("// NULL", "// NULL", "// NULL"),
        ("/** @var NULL */", "/** @var NULL */", "/** @var NULL */"),
        ("'NULL';", "'NULL';", "'NULL';"),
        ("NEW NULL;", "NEW NULL;", "NEW NULL;"),
        (
            "class A EXTENDS False {}",
            "class A EXTENDS False {}",
            "class A EXTENDS False {}",
        ),
        (
            "class A IMPLEMENTS True {}",
            "class A IMPLEMENTS True {}",
            "class A IMPLEMENTS True {}",
        ),
        (
            "$a INSTANCEOF NULL;",
            "$a INSTANCEOF NULL;",
            "$a INSTANCEOF NULL;",
        ),
        ("NAMESPACE Null;", "NAMESPACE Null;", "NAMESPACE Null;"),
        (
            "switch ($a) { CASE NULL; }",
            "switch ($a) { CASE NULL; }",
            "switch ($a) { CASE NULL; }",
        ),
    ];
    for (src, lower, upper) in cases {
        for (f, want) in [
            (ConstantCase { upper: false }, lower),
            (ConstantCase { upper: true }, upper),
        ] {
            let (got, changed) = apply(&f, &format!("<?php\n{src}\n"));
            assert_eq!(got, format!("<?php\n{want}\n"), "upper={} {src}", f.upper);
            assert_eq!(changed, src != want, "upper={} {src}", f.upper);
        }
    }
}

#[test]
fn lowercase_static_reference() {
    let f = &LowercaseStaticReference;
    assert_fixes(
        f,
        "<?php SELF::x(); PARENT::y(); Static::z();",
        "<?php self::x(); parent::y(); static::z();",
    );
    assert_fixes(f, "<?php SELF::make();", "<?php self::make();");
    assert_keeps(f, "<?php return new Name(ObjectReference::SELF);");
    assert_keeps(
        f,
        "<?php class A {\n    public const string PARENT = 'parent';\n}",
    );
    assert_keeps(f, "<?php if ($x === ObjectReference::STATIC) {}");
}

#[test]
fn magic_constant_casing() {
    let f = &MagicConstantCasing;
    assert_fixes(
        f,
        "<?php echo __line__, __dir__;",
        "<?php echo __LINE__, __DIR__;",
    );
    assert_keeps(
        f,
        "<?php enum E { case __class__; case __dir__ = 1; } class A { const int __line__ = 1; function __file__() {} } f(__method__: A::__trait__, b: $a->__namespace__);",
    );
    assert_fixes(
        f,
        "<?php\nclass A { public int $p { get => __property__; } }\necho __compiler_halt_offset__, A::CLASS, $a::Class, A:: /* c */ CLASS, $a->CLASS;\n",
        "<?php\nclass A { public int $p { get => __PROPERTY__; } }\necho __compiler_halt_offset__, A::class, $a::class, A:: /* c */ class, $a->CLASS;\n",
    );
}

#[test]
fn no_singleline_whitespace_before_semicolons() {
    let f = &NoSinglelineWhitespaceBeforeSemicolons;
    assert_fixes(f, "<?php $x = 1 ; $y = 2  ;", "<?php $x = 1; $y = 2;");
    assert_keeps(f, "<?php $x = 1\n;");
    assert_keeps(f, "<?php for ($i = 0; ; ++$i) {}");
}

#[test]
fn no_whitespace_in_blank_line() {
    assert_fixes(
        &NoWhitespaceInBlankLine,
        "<?php\n$a = 1;\n   \n$b = 2;\n",
        "<?php\n$a = 1;\n\n$b = 2;\n",
    );
}

#[test]
fn no_leading_namespace_whitespace() {
    assert_fixes(
        &NoLeadingNamespaceWhitespace,
        "<?php\n    namespace App;\n",
        "<?php\nnamespace App;\n",
    );
}

#[test]
fn halt_compiler_data_is_left_alone() {
    let src = "<?php\n\n$a = 1;\n__halt_compiler();\nSTRLEN('x'); if ($a) { echo 1 ; }\n";
    for f in all() {
        let (got, _) = apply(f.as_ref(), src);
        // DeclareStrictTypes adds its declare at the top
        let data = |v: &str| v.split_once("__halt_compiler();").unwrap().1.to_string();
        assert_eq!(data(&got), data(src), "{}", f.name());
    }
}

#[test]
fn elseif() {
    assert_fixes(
        &Elseif,
        "<?php if ($a) {} else if ($b) {}",
        "<?php if ($a) {} elseif ($b) {}",
    );
    assert_fixes(
        &Elseif,
        "<?php if ($a) {} else\nif ($b) {}",
        "<?php if ($a) {} elseif ($b) {}",
    );
}

#[test]
fn operators() {
    let f = &ObjectOperatorWithoutWhitespace;
    assert_fixes(f, "<?php $a -> b -> c();", "<?php $a->b->c();");
    assert_keeps(f, "<?php $a\n    ->b();");
    assert_fixes(
        &StandardizeNotEquals,
        "<?php if ($a <> $b) {}",
        "<?php if ($a != $b) {}",
    );
}

#[test]
fn casts() {
    assert_fixes(&LowercaseCast, "<?php $x = (INT)$y;", "<?php $x = (int)$y;");
    assert_keeps(&LowercaseCast, "<?php foo(INT); $a = $b(STRING);");
    assert_fixes(
        &ShortScalarCast,
        "<?php $x = (integer)$y; $z = (boolean)$w;",
        "<?php $x = (int)$y; $z = (bool)$w;",
    );
}

#[test]
fn magic_method_casing() {
    let f = &MagicMethodCasing;
    assert_fixes(
        f,
        "<?php class A { public function __CONSTRUCT() {} public function __tostring() {} }",
        "<?php class A { public function __construct() {} public function __toString() {} }",
    );
    assert_keeps(
        f,
        "<?php class A {\n    public const string __SET = '__set';\n}",
    );
}

#[test]
fn full_opening_tag() {
    let f = &FullOpeningTag;
    assert_fixes(f, "<? echo 1;", "<?php echo 1;");
    assert_fixes(f, "<?PHP\nfoo();\n", "<?php\nfoo();\n");
    assert_fixes(f, "<p>\n<?\n", "<p>\n<?php\n");
    assert_fixes(f, "<?", "<?php");
    // the first tag turns the rest into code, where the string keeps its "<?"
    assert_fixes(
        f,
        "<? echo '<? '; ?> <? b();",
        "<?php echo '<? '; ?> <?php b();",
    );
    assert_keeps(f, "<?$x;");
    assert_keeps(f, "<?= $x;");
    assert_keeps(f, "<?xml version=\"1.0\"?>");
    assert_keeps(f, "<?php echo '<? ';");
}

#[test]
fn linebreak_after_opening_tag() {
    let f = &LinebreakAfterOpeningTag;
    assert_fixes(f, "<?php $a = 1;\necho $a;\n", "<?php\n$a = 1;\necho $a;\n");
    assert_keeps(f, "<?php\n$a = 1;\n");
    assert_keeps(f, "<?php ?>");
}

#[test]
fn blank_line_after_opening_tag() {
    let f = &BlankLineAfterOpeningTag;
    for (src, want) in [
        ("<?php\n$a = 1;\n", "<?php\n\n$a = 1;\n"),
        ("<?php $a = 1;\n$b = 2;\n", "<?php\n\n$a = 1;\n$b = 2;\n"),
        ("<?php /* c */\n$a = 1;\n", "<?php\n\n/* c */\n$a = 1;\n"),
        ("<?php\t$a = 1;\n", "<?php\n\n$a = 1;\n"),
        ("<?php  $a = 1;\n", "<?php\n\n $a = 1;\n"),
        ("<?php echo 1; // x\n", "<?php\n\necho 1; // x\n"),
        ("<?php\n    $a = 1;\n", "<?php\n\n    $a = 1;\n"),
        ("<?php\r\n$a = 1;\r\n", "<?php\r\n\n$a = 1;\r\n"),
        (
            "#!/usr/bin/env php\n<?php\n$a = 1;\n",
            "#!/usr/bin/env php\n<?php\n\n$a = 1;\n",
        ),
        ("<?php\n$a = 1;\n?>\n", "<?php\n\n$a = 1;\n?>\n"),
        ("<?php \n", "<?php\n\n"),
        ("<?php\n  ", "<?php\n\n  "),
    ] {
        assert_fixes(f, src, want);
    }
    for src in [
        "<?php\n\n$a = 1;\n",
        "<?php $a = 1;",
        "<?php\n \n$a = 1;\n",
        "<?php\n$a = 1;\n?>\n<p>x</p>\n",
        "<?php\n$a = 1; ?>\n<?php $b = 2;\n",
        "<?php\n$a = 1;\n?>\n<?= $a ?>\n",
        "<?php\n",
        "<?php\r\n",
        "#!/usr/bin/env php\n<?php\n",
        "<?php\n$a = 1;\n__halt_compiler();\ndata",
        "",
    ] {
        assert_keeps(f, src);
    }
}

/// Expected output is what PHP-CS-Fixer produces, per blink's test.
#[test]
fn semicolon_after_instruction() {
    for (src, want) in [
        ("<?php $a++//a ?>", "<?php $a++;//a ?>"),
        ("<?php $b++ /**/ ?>", "<?php $b++; /**/ ?>"),
        ("<?php $b++?>", "<?php $b++;?>"),
        ("<?php echo 123 ?>", "<?php echo 123; ?>"),
        ("<?php echo 123\n\t?>", "<?php echo 123;\n\t?>"),
        ("<?php ?>", "<?php ?>"),
        ("<?php ; ?>", "<?php ; ?>"),
        ("<?php if($a){}", "<?php if($a){}"),
        ("<?php while($a > $b){}", "<?php while($a > $b){}"),
        (
            "<?php if ($a == 5): ?>\nA is equal to 5\n<?php endif; ?>\n<?php switch ($foo): ?>\n<?php case 1: ?>\n...\n<?php endswitch ?>",
            "<?php if ($a == 5): ?>\nA is equal to 5\n<?php endif; ?>\n<?php switch ($foo): ?>\n<?php case 1: ?>\n...\n<?php endswitch; ?>",
        ),
        (
            "<?php if ($a == 5) { ?>\nA is equal to 5\n<?php } ?>",
            "<?php if ($a == 5) { ?>\nA is equal to 5\n<?php } ?>",
        ),
        (
            "<?= '1_' ?> <?php ?><?= 1; ?>",
            "<?= '1_'; ?> <?php ?><?= 1; ?>",
        ),
        (
            "<?php echo 1 ?>\n<?php if ($a): ?>\n<?php endif ?>\n<?php ?>\n<?= $a ?>\n",
            "<?php echo 1; ?>\n<?php if ($a): ?>\n<?php endif; ?>\n<?php ?>\n<?= $a; ?>\n",
        ),
        (
            "<?php $a->{'b'} ?>\n<?php echo 1; ?>\n<?php echo 1 // c ?>\n<?php echo 1 /* c */ ?>\n<?php foo() ?>\n",
            "<?php $a->{'b'}; ?>\n<?php echo 1; ?>\n<?php echo 1; // c ?>\n<?php echo 1; /* c */ ?>\n<?php foo(); ?>\n",
        ),
        (
            "<?php if ($a) { ?>x<?php } else { ?>y<?php } ?>\n<?php ${'a'} ?>\n<?php $b = <<<EOT\nx\nEOT ?>\n",
            "<?php if ($a) { ?>x<?php } else { ?>y<?php } ?>\n<?php ${'a'}; ?>\n<?php $b = <<<EOT\nx\nEOT; ?>\n",
        ),
    ] {
        if src != want {
            assert_fixes(&SemicolonAfterInstruction, src, want);
        }
        assert_keeps(&SemicolonAfterInstruction, want);
    }
}

mod blink_cases;

/// Sources that blink, like PHP-CS-Fixer, turns into different or invalid code,
/// or that it does not fix in full.
#[rustfmt::skip]
const BROKEN_BY_BLINK: &[&[u8]] = &[
    b"<?php $a = 0 === strlen($b,);\n",
    b"<?php\n                    function a()\n                    {\n                        $A = $c + 1; /*\nvar names are case-insensitive */ return $a   ;}\n                ",
    b"<?php\ndo {\n} while (true) ?>\n",
    b"<?php echo \"\\\\$${a}\";",
    b"<?php\n\"\\b\";\n\"\\\\b\";\n\"\\\\\\b\";\n\"\\\\\\\\b\";\n\"\\\\\\\\\\b\";\n\"\\\\\\\\\\\\b\";\n\"\\\\\\\\\\\\\\b\";\n\"\\\\\\\\\\\\\\\\b\";\n\"\\$v\";\n\"\\\\$v\";\n\"\\{$v}\";\n\"\\\\{$v}\";\n\"\\n\";\n\"\\\\n\";",
    b"<?php\n\"\\b\";\n\"\\b\";\n\"\\\\\\b\";\n\"\\\\\\b\";\n\"\\\\\\\\\\b\";\n\"\\\\\\\\\\b\";\n\"\\\\\\\\\\\\\\b\";\n\"\\\\\\\\\\\\\\b\";\n\"\\$v\";\n\"\\\\$v\";\n\"\\{$v}\";\n\"\\\\{$v}\";\n\"\\n\";\n\"\\\\n\";",
    b"<?php\n<<<EOD\n\\$v\n\\\\$v\n\\{$v}\n\\\\{$v}\n\\n\n\\\\n\n\\b\n\\\\b\n\\\\\\b\n\\\\\\\\b\n\\\\\\\\\\b\n\\\\\\\\\\\\b\n\\\\\\\\\\\\\\b\nEOD;",
    b"<?php\n<<<EOD\n\\$v\n\\\\$v\n\\{$v}\n\\\\{$v}\n\\n\n\\\\n\n\\b\n\\b\n\\\\\\b\n\\\\\\b\n\\\\\\\\\\b\n\\\\\\\\\\b\n\\\\\\\\\\\\\\b\nEOD;",
    b"<?php\n/** @A(x=\"a\\\"b=c\", y=1) */\nclass C {}\n",
    b"<?php implode($a, ', ' . $b);",
    b"<?php dirname(dirname($a), 0x2);",
    b"<?php dirname(dirname($b, 017));",
    b"<?php dirname(dirname($b, 0777777777777777777777));",
    b"<?php dirname(dirname($b, 0b11));",
    b"<?php dirname(dirname($b, 1_000));",
    b"<?php dirname(dirname($b, 9223372036854775807));",
    b"<?php\n$x = pow(pow(-1, 2), pow(-3, 4));\n$x = pow(pow(1, -2), 3);\n$x = pow(1, pow(2, pow(-3, 4)));",
    b"<?php\n$x = A::{'b'}() ? A::{'b'}() : 1;\n$y = A::{'b'} ? A::{'b'} : 1;\n$z = A::{'b'}::C ?  : 1;\n$w = $a-> {'b'} ? $a-> {'b'} : 1;\n$v = $c . A::{'b'} ? 1 : 2;\n",
    b"<?php\n$x = A::{'b'}() ? A::{'b'}() : 1;\n$y = A::{'b'} ? A::{'b'} : 1;\n$z = A::{'b'}::C ? A::{'b'}::C : 1;\n$w = $a-> {'b'} ? $a-> {'b'} : 1;\n$v = $c . A::{'b'} ? 1 : 2;\n",
    b"<?php\n$x = A::{'b'}()::{'c'}::D ? A::{'b'}()::{'c'}::D : 1;\n$y = $c ?  : A::{'b'};\n$z = $c ?  : A::{'b'} ?>\n",
    b"<?php\n$x = A::{'b'}()::{'c'}::D ? A::{'b'}()::{'c'}::D : 1;\n$y = $c ? $c : A::{'b'};\n$z = $c ? $c : A::{'b'} ?>\n",
    b"<?php\nsettype($value, \"$type\");\nsettype($value, <<<'T'\nint\nT);\nsettype($value, 'int' . '');\nsettype($value, b'int');\nsettype($value, 'NULL');\nsettype($value, '\"int\"');",
    b"<?php\n$a = [$o, \"m\"](function () {})->call($b);\n",
    b"<?php $a = [$o, \"m\"](function () {})->call($b);",
];

#[test]
fn does_not_break_code() {
    // blink removes the "?>"
    assert_keeps(
        &EmptyLoopCondition::default(),
        "<?php\ndo {\n} while (true) ?>\n",
    );
    // blink joins the "$" and the new "{$a}" to a variable variable
    assert_fixes(
        &SimpleToComplexStringVariable,
        r#"<?php echo "\\$${a}";"#,
        r#"<?php echo "\\\${$a}";"#,
    );
    // blink writes "$a['b';]"
    assert_keeps(
        &MultilineWhitespaceBeforeSemicolons::default(),
        "<?php\n$a = $a['b'] // c\n;\n",
    );
    // blink writes "@see Foo} and {@see Bar"
    assert_keeps(
        &PhpdocTagType::default(),
        "<?php\n/**\n * {@see Foo} and {@see Bar}\n */\n",
    );
    // PHP-CS-Fixer 3.95.33 moves the else out of the first if; fixed upstream
    // in PHP-CS-Fixer#10033, unreleased
    assert_keeps(
        &NoUselessElse,
        "<?php\nif ($a) if ($b) return 1; else return 2;\n",
    );
    assert_keeps(
        &NoSuperfluousElseif,
        "<?php\nif ($a) if ($b) return 1; elseif ($c) return 2;\n",
    );
    // blink gives the last else to the second if
    assert_keeps(
        &NoUselessElse,
        "<?php\nif ($a) if ($b) b(); else {} else c();\n",
    );
    // blink puts the second loop in the if
    assert_fixes(
        &ControlStructureBraces,
        "<?php\nif ($a) do { b(); } while ($c); while ($d) { e(); }\n",
        "<?php\nif ($a) { do { b(); } while ($c); } while ($d) { e(); }\n",
    );
}

/// Every source in blink's tests for a ported rule gives what blink gives.
#[test]
fn matches_blink_on_its_test_sources() {
    let fixers = all();
    let mut failures = Vec::new();
    for (name, src, want) in blink_cases::CASES {
        if BROKEN_BY_BLINK.contains(src) {
            continue;
        }
        let f = fixers
            .iter()
            .find(|f| f.name() == *name)
            .expect("unknown rule");
        let mut s = Stream::from_source(src);
        let changed = f.is_candidate(&s) && f.fix(&mut s);
        s.clear_empty_tokens();
        let got = s.render();
        if got != *want || (!changed && got != *src) {
            failures.push(format!(
                "{name}\n  src:  {:?}\n  got:  {:?}\n  want: {:?}",
                String::from_utf8_lossy(src),
                String::from_utf8_lossy(&got),
                String::from_utf8_lossy(want)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn does_not_break_expressions() {
    // blink writes "\\{$a}", which loses the braces
    assert_keeps(
        &StringImplicitBackslashes::default(),
        r#"<?php echo "\{$a}";"#,
    );
    assert_fixes(
        &StringImplicitBackslashes::default(),
        r#"<?php echo "\d{$a}";"#,
        r#"<?php echo "\\d{$a}";"#,
    );
    // blink ends the command at the quote
    assert_keeps(
        &StringImplicitBackslashes::default(),
        r"<?php echo `a \` b`;",
    );
    // blink writes "$a[1_000]"
    assert_keeps(
        &NumericLiteralSeparator::default(),
        r#"<?php echo "$a[1000]";"#,
    );
    // a hook must return a value
    assert_keeps(
        &SimplifiedNullReturn,
        "<?php\nclass A {\n    public $a { get { return null; } }\n}\n",
    );
    // blink removes the import that "$$name" reads
    assert_keeps(
        &LambdaNotUsedImport,
        "<?php\n$f = function () use ($a) { $name = 'a'; return $$name; };\n",
    );
    assert_fixes(
        &LambdaNotUsedImport,
        "<?php\n$f = function () use ($a, $b) { return $b; };\n",
        "<?php\n$f = function () use ( $b) { return $b; };\n",
    );
}

#[test]
fn adds_tokens_up_to_the_last_class() {
    let class = "class A { function __construct(private $a) {} }\n";
    let fixed = "class A { function __construct(\n    private $a\n) {} }\n";
    assert_fixes(
        &MultilinePromotedProperties::default(),
        &format!("<?php\n{}", class.repeat(9)),
        &format!("<?php\n{}", fixed.repeat(9)),
    );
    let class = "class A {\n    const A = 1;\n    const B = 1;\n}\n";
    let fixed = "class A {\n    const A = 1;\n\n    const B = 1;\n}\n";
    assert_fixes(
        &ClassAttributesSeparation::default(),
        &format!("<?php\n{}", class.repeat(9)),
        &format!("<?php\n{}", fixed.repeat(9)),
    );
}

#[test]
fn ordered_types_keeps_the_static_modifier() {
    // blink writes "Collector|staticnull"
    assert_keeps(
        &OrderedTypes,
        "<?php\nclass A { private static null|Collector $a = null; }\n",
    );
    assert_fixes(
        &OrderedTypes,
        "<?php\nclass A { private static int|\\B|null $a = null; }\n",
        "<?php\nclass A { private static null|\\B|int $a = null; }\n",
    );
}

#[test]
fn php_unit_method_casing_renames_names_in_use() {
    assert_fixes(
        &PhpUnitMethodCasing,
        "<?php\nclass ATest extends TestCase { function test_a_b() {} }\n",
        "<?php\nclass ATest extends TestCase { function testAB() {} }\n",
    );
    // like PHP-CS-Fixer, which does not look for the callers
    assert_fixes(
        &PhpUnitMethodCasing,
        "<?php\nclass ATest extends TestCase { function test_a() {} #[Depends('test_a')] function testB() {} }\n",
        "<?php\nclass ATest extends TestCase { function testA() {} #[Depends('test_a')] function testB() {} }\n",
    );
    assert_fixes(
        &PhpUnitMethodCasing,
        "<?php\nclass ATest extends TestCase { function test_a() { $this->test_a(); } /** @depends test_a */ function testB() {} }\n",
        "<?php\nclass ATest extends TestCase { function testA() { $this->test_a(); } /** @depends testA */ function testB() {} }\n",
    );
}

#[test]
fn doctrine_annotations_keep_text_after_an_open_string() {
    // blink adds a quote
    let src = "<?php\n/** @A(x=\"a\\\"b=c\", y=1) */\nclass C {}\n";
    assert_keeps(&DoctrineAnnotationArrayAssignment::default(), src);
    assert_keeps(&DoctrineAnnotationBraces::default(), src);
    assert_keeps(&DoctrineAnnotationIndentation::default(), src);
    assert_keeps(&DoctrineAnnotationSpaces::default(), src);
    // blink drops the "$" and the "%"
    assert_keeps(
        &DoctrineAnnotationSpaces::default(),
        "<?php\n/** @A($a, 5%) */\nclass C {}\n",
    );
}

#[test]
fn rules_are_listed_in_execution_order() {
    let priorities: Vec<i32> = all().iter().map(|f| f.priority()).collect();
    assert!(priorities.is_sorted_by(|a, b| a >= b), "{priorities:?}");
}

#[test]
fn no_useless_return() {
    assert_fixes(
        &NoUselessReturn,
        "<?php\nfunction f() {\n    a();\n    return;\n}\n",
        "<?php\nfunction f() {\n    a();\n    \n}\n",
    );
    assert_keeps(
        &NoUselessReturn,
        "<?php\nfunction f() {\n    return 1;\n}\n",
    );
    assert_keeps(&NoUselessReturn, "<?php\nif ($a) {\n    return;\n}\n");
}

#[test]
fn single_import_per_statement_keeps_a_commented_group() {
    assert_keeps(
        &SingleImportPerStatement::default(),
        "<?php\nuse Foo\\{A, // first\n    B};\n",
    );
}

#[test]
fn risky_rules_do_not_break_code() {
    // blink writes "null === $a && $b"
    assert_fixes(
        &IsNull,
        "<?php $x = is_null($a && $b);",
        "<?php $x = null === ($a && $b);",
    );
    // blink writes "'x' . null === $a"
    assert_fixes(
        &IsNull,
        "<?php $x = 'x' . is_null($a);",
        "<?php $x = 'x' . (null === $a);",
    );
    // blink imports mb_strlen twice
    assert_fixes(
        &MbStrFunctions,
        "<?php\nuse function mb_strlen;\nuse function strlen;\nstrlen($a);\n",
        "<?php\nuse function mb_strlen;\nuse function strlen;\nmb_strlen($a);\n",
    );
    // blink moves the first string only
    assert_keeps(&ImplodeCall, "<?php implode($a, ',' . $b);");
    assert_keeps(&CombineNestedDirname, "<?php dirname(dirname($a), 0x2);");
    // an argument after these is a fatal error
    assert_keeps(&StrictParam, "<?php base64_decode(...$a);");
    assert_keeps(&StrictParam, "<?php in_array(needle: $a, haystack: $b);");
    assert_fixes(
        &StrictParam,
        "<?php in_array($a, $b,);",
        "<?php in_array($a, $b, true,);",
    );
    // "%%" prints one "%"
    assert_keeps(&NoUselessSprintf, "<?php $x = sprintf('100%%');");
    assert_keeps(&NoUselessPrintf, "<?php printf('100%%');");
    assert_keeps(
        &NoUselessSprintf,
        "<?php $x = sprintf($a ? 'b' : 'c') . 'd';",
    );
    assert_keeps(&RegularCallableCall, "<?php call_user_func('not a name');");
}

#[test]
fn array_push_needs_one_value_and_no_result() {
    assert_fixes(
        &ArrayPush,
        "<?php\narray_push($this->a['b'], $c);\n",
        "<?php\n$this->a['b'][] = $c;\n",
    );
    assert_keeps(&ArrayPush, "<?php\n$count = array_push($a, $b);\n");
    assert_keeps(&ArrayPush, "<?php\narray_push($a, $b, $c);\n");
    assert_keeps(&ArrayPush, "<?php\narray_push($a, ...$b);\n");
}

#[test]
fn risky_rules_do_not_break_statements() {
    // blink takes the statements after the first one out of the if
    assert_keeps(
        &NoUnsetOnProperty,
        "<?php if ($a) unset($a->b, $a->c); else unset($b->a, $b);",
    );
    assert_fixes(
        &NoUnsetOnProperty,
        "<?php if ($a) unset($a->b);",
        "<?php if ($a) $a->b = null;",
    );
    // blink takes the cast for a call
    assert_keeps(
        &NoUnsetOnProperty,
        "<?php $a = (unset) $b; function c(D $d) {}",
    );
    // there is no "yield ...$a" or "yield &$a"
    assert_keeps(
        &YieldFromArrayToYields,
        "<?php function a() { yield from [1, ...$a]; yield from [&$a]; }",
    );
    assert_keeps(
        &YieldFromArrayToYields,
        "<?php function a() { yield from [1, 2] + $a; }",
    );
    // the import is no function with a default value
    assert_keeps(
        &NoUnreachableDefaultArgumentValue,
        "<?php use function a; b($c = 1, $d);",
    );
}

#[test]
fn only_classes_that_can_be_readonly_get_the_keyword() {
    for property in ["public $a;", "static ?int $a;", "static public $a;"] {
        assert_keeps(
            &PhpdocReadonlyClassCommentToKeyword,
            &format!("<?php\n/** @readonly */\nclass A {{ {property} }}\n"),
        );
    }
    assert_fixes(
        &PhpdocReadonlyClassCommentToKeyword,
        "<?php\n/** @readonly */\nclass A { public ?array $a, $b; }\n",
        "<?php\n\nreadonly class A { public ?array $a, $b; }\n",
    );
}

#[test]
fn strings_keep_their_characters() {
    // the last byte of "\u{e0}" is a space in Latin-1
    assert_keeps(&NoTrailingWhitespaceInString, "<?php $a = '\u{e0}\nb';");
    assert_fixes(
        &NoTrailingWhitespaceInString,
        "<?php $a = 'a\u{a0} \nb';",
        "<?php $a = 'a\nb';",
    );
    assert_fixes(
        &NonPrintableCharacter::default(),
        "<?php $a = '\\\\a\\'\"$b\u{a0}';",
        "<?php $a = \"\\\\a'\\\"\\$b\\u{a0}\";",
    );
}

#[test]
fn data_providers_are_renamed_as_whole_words() {
    let class = |name: &str| {
        format!(
            "<?php\nclass ATest extends TestCase {{\n/** @dataProvider {name}\n * @dataProvider dataB */\nfunction testC($a) {{}}\nstatic function {name}() {{}}\n}}\n"
        )
    };
    assert_fixes(
        &PhpUnitDataProviderName::default(),
        &class("data"),
        &class("provideCCases"),
    );
}

#[test]
fn get_class_without_arguments_is_self() {
    assert_fixes(
        &FunctionToConstant::default(),
        "<?php class A { function b() { return get_class() . \\get_class( ); } }",
        r##"<?php class A { function b() { return self::class . self::class ; } }"##,
    );
}

#[test]
fn strict_types_stays_the_first_statement() {
    assert_fixes(
        &DeclareStrictTypes::default(),
        "#!/usr/bin/env php\n<?php\necho 1;\n",
        "#!/usr/bin/env php\n<?php declare(strict_types=1);\necho 1;\n",
    );
    assert_keeps(
        &DeclareStrictTypes::default(),
        "#!/usr/bin/env php\n<html><?php\necho 1;\n",
    );
}

#[test]
fn doc_lines_go_only_when_the_comment_stays_whole() {
    // blink removes the line with the start or the end of the comment
    assert_keeps(
        &RemoveDeadParam,
        "<?php\n/** @param $a\n * @param int $b */\nfunction a($a, $b) {}\n",
    );
    assert_keeps(
        &RemoveDeadVarThis,
        "<?php\n/** Foo\n * @var A $this */\n$a = 1;\n",
    );
    assert_fixes(
        &RemoveDeadParam,
        "<?php\n/**\n * @param $a\n * @param int $b\n */\nfunction a($a, $b) {}\n",
        "<?php\n/**\n * @param int $b\n */\nfunction a($a, $b) {}\n",
    );
}

#[test]
fn a_removed_comment_still_separates_code() {
    // blink writes "elsed();"
    assert_fixes(
        &RemoveDeadParam,
        "<?php\nif ($a) { c(); } else// @param $a\n d();\n",
        "<?php\nif ($a) { c(); } else\n d();\n",
    );
}

#[test]
fn symplify_rules_go_first_among_equal_priorities() {
    let rules = ecs_rust::rules::all();
    let position = |name: &str| {
        rules
            .iter()
            .position(|rule| rule.name().ends_with(name))
            .unwrap()
    };
    let symplify = position(r"\BlankLineAfterStrictTypesFixer");
    assert_eq!(rules[symplify].priority(), 0);
    assert!(symplify < position(r"\ArrayPushFixer"));
}
