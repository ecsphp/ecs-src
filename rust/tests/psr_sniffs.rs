use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

/// Fixes src to want, and leaves want alone.
fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    assert_eq!(fix(f, src), want, "{src}");
    assert_eq!(fix(f, want), want);
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_eq!(fix(f, src), src);
}

#[test]
fn spaces_words() {
    assert_fixes(
        &LanguageConstructSpacing,
        "<?php\necho\"x\";\nreturn\n   $a;\nfunction () { yield   from  [1]; };\n",
        "<?php\necho \"x\";\nreturn $a;\nfunction () { yield from [1]; };\n",
    );
    assert_keeps(
        &LanguageConstructSpacing,
        "<?php\nnamespace\\foo();\nprint(1);\nreturn;\n",
    );
    assert_fixes(
        &SpaceBeforeCast,
        "<?php\n$a =(int)  $b .  (string) $c .b'x';\n    (bool) $d;\n",
        "<?php\n$a = (int)  $b . (string) $c . b'x';\n    (bool) $d;\n",
    );
    assert_keeps(&SpaceBeforeCast, "<?php\n$a = (int");
    assert_fixes(
        &ReturnTypeDeclarationSniff,
        "<?php\nfunction a()  :int {}\n$a = fn() :  ?int => 1;\n$b = function () use ($c):int {};\n",
        "<?php\nfunction a(): int {}\n$a = fn(): ?int => 1;\n$b = function () use ($c): int {};\n",
    );
    assert_fixes(
        &ReturnTypeDeclarationSniff,
        "<?php function a() : int",
        "<?php function a(): int",
    );
    assert_keeps(
        &ReturnTypeDeclarationSniff,
        "<?php\nfunction a() /* b */ :/* c */int {}\n",
    );
}

#[test]
fn adds_parentheses_of_new() {
    assert_fixes(
        &ClassInstantiation,
        "<?php\n$a = [new Foo, new \\A\\B /* c */, new $b->c['d'], new static];\n",
        "<?php\n$a = [new Foo(), new \\A\\B() /* c */, new $b->c['d'](), new static()];\n",
    );
    assert_keeps(
        &ClassInstantiation,
        "<?php\nnew class {};\nnew #[A] class {};\nnew ($a);\n",
    );
}

#[test]
fn removes_blank_lines_in_braces() {
    let src = "<?php\nclass A\n{\n\n\n    function b() {\n\n        c();\n\n    }\n\n}\n";
    assert_fixes(
        &OpeningBraceSpace,
        src,
        "<?php\nclass A\n{\n    function b() {\n\n        c();\n\n    }\n\n}\n",
    );
    assert_fixes(
        &FunctionOpeningBraceSpace,
        src,
        "<?php\nclass A\n{\n\n\n    function b() {\n        c();\n\n    }\n\n}\n",
    );
    assert_fixes(
        &FunctionClosingBrace,
        src,
        "<?php\nclass A\n{\n\n\n    function b() {\n\n        c();\n    }\n\n}\n",
    );
}

#[test]
fn orders_modifiers() {
    assert_fixes(
        &PropertyDeclaration,
        "<?php\nclass A {\n    static public int   $a;\n    readonly private(set) public ?B\n        $b;\n    public final $c, $d;\n}\n",
        "<?php\nclass A {\n    public static int $a;\n    public private(set) readonly ?B $b;\n    final public $c, $d;\n}\n",
    );
    assert_keeps(
        &PropertyDeclaration,
        "<?php\nstatic  $a;\nfunction b(int  $c) { static  $d; }\nclass A { function b(int  $c) { static  $d; } }\n",
    );
    assert_fixes(
        &MethodDeclaration,
        "<?php\nabstract class A {\n    static public final function b() {}\n    protected abstract function &c();\n}\n",
        "<?php\nabstract class A {\n    final public static function b() {}\n    abstract protected function &c();\n}\n",
    );
    // blink leaves the end of the comment
    assert_fixes(
        &MethodDeclaration,
        "<?php\nclass A {\n    static/* b\n    c */public function d() {}\n}\n",
        "<?php\nclass A {\n    /* b\n    c */public static function d() {}\n}\n",
    );
}

#[test]
fn leaves_a_blank_line_after_the_namespace() {
    for gap in ["\n", "\n\n\n\n"] {
        assert_fixes(
            &NamespaceDeclaration,
            &format!("<?php\nnamespace A;{gap}use B;\n"),
            "<?php\nnamespace A;\n\nuse B;\n",
        );
    }
    // blink puts the line break into the text
    assert_keeps(
        &NamespaceDeclaration,
        "<?php\nnamespace A; echo <<<B\n$c\nB;\n",
    );
    assert_keeps(
        &NamespaceDeclaration,
        "<?php\nnamespace A { b(); } ?>\n<?php namespace C {}",
    );
}
