use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    DisallowArrayTypeHintSyntax, DisallowCommentAfterCode, DisallowOneLinePropertyDocComment,
    FullyQualifiedGlobalConstants, PostStatementCommentSniff, ThrowsAnnotationsOrder,
    UseFromSameNamespace, UselessConstantTypeHint, UselessFunctionDocComment,
    UselessInheritDocComment,
};
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want);
    assert_eq!(changed, src != want);
}

#[track_caller]
fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_fixes(f, src, src);
}

#[test]
fn comment_after_a_statement() {
    let f = &PostStatementCommentSniff;
    assert_fixes(
        f,
        "<?php foo(); // a\nbar();",
        "<?php foo(); \n// a\nbar();",
    );
    assert_fixes(f, "<?php foo();// a\r\n", "<?php foo();\r\n// a\r\n");
    assert_keeps(f, "<?php if (a()) {\n} // a\nif (\n    $a // b\n) {}");
    assert_keeps(
        f,
        "<?php foo(); // @phpstan-ignore a\nfoo(); // phpcs:ignore\nfoo(); # a",
    );
}

#[test]
fn comment_before_its_code() {
    let f = &DisallowCommentAfterCode;
    assert_fixes(
        f,
        "<?php\nif ($a) {\n    foo(); // a\n}\n",
        "<?php\nif ($a) {\n\t// a\n    foo();\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nif ($a) {\n} else { // a\n    foo();\n} // b\n",
        "<?php\nif ($a) {\n} else {\n\t// a\n    foo();\n}\n// b\n",
    );
    assert_keeps(f, "<?php\nfoo(/* a */ $b);\n// a\n");
}

#[test]
fn comment_stays_out_of_text() {
    let f = &DisallowCommentAfterCode;
    assert_keeps(f, "<?php\n$a = new /** @internal */\nclass {};\n");
    assert_keeps(f, "<b><?php foo(); // a\n");
    assert_keeps(f, "<?php // a\nfoo();");
    assert_keeps(f, "<?php\n/* a\n*/ foo(); // b\n");
    assert_fixes(
        f,
        "<?php\n$a = <<<EOT\n    b\nEOT; // c\n",
        "<?php\n// c\n$a = <<<EOT\n    b\nEOT;\n",
    );
}

#[test]
fn doc_comment_of_a_property() {
    let f = &DisallowOneLinePropertyDocComment;
    assert_fixes(
        f,
        "<?php class A {\n  /** @var int */\n  public $a;\n}",
        "<?php class A {\n  /**\n   * @var int\n   */\n  public $a;\n}",
    );
    assert_keeps(f, "<?php class A {\n  /** @var int */\n  const A = 1;\n}");
}

#[test]
fn doc_comment_that_repeats_the_types() {
    let f = &UselessFunctionDocComment;
    assert_fixes(
        f,
        "<?php\n/**\n * @param int $a\n * @param \\A\\B|null $b\n * @return void\n */\nfunction a(int $a, ?\\A\\B $b): void {}",
        "<?php\nfunction a(int $a, ?\\A\\B $b): void {}",
    );
    assert_fixes(
        f,
        "<?php namespace A;\nuse B\\C;\n/** @return \\B\\C */\nfunction a(): C {}",
        "<?php namespace A;\nuse B\\C;\nfunction a(): C {}",
    );
    assert_fixes(
        f,
        "<?php\n/** */\n/** @return int */\nfunction a(): int {}",
        "<?php\nfunction a(): int {}",
    );
    for doc in [
        "@param positive-int $a",
        "@param int $a why",
        "@param int $b",
        "@return int",
        "@param int $a\n * @deprecated",
        "Text",
        "{@inheritdoc}",
    ] {
        assert_keeps(
            f,
            &format!("<?php\n/**\n * {doc}\n */\nfunction a(int $a) {{}}"),
        );
    }
    // the parser needs the space after "/**"
    assert_keeps(f, "<?php\n/**@return B[] */\nfunction a(): array {}");
}

#[test]
fn doc_comment_that_only_inherits() {
    let f = &UselessInheritDocComment;
    assert_fixes(
        f,
        "<?php class A {\n    /**\n     * {@inheritdoc}\n     */\n    function a(int $a): int {}\n}",
        "<?php class A {\n    function a(int $a): int {}\n}",
    );
    assert_keeps(
        f,
        "<?php class A {\n    /** @inheritdoc */\n    function a($a): int {}\n}",
    );
    assert_keeps(
        f,
        "<?php class A {\n    /** @inheritdoc */\n    function a(): array {}\n}",
    );
}

#[test]
fn removed_doc_comment_leaves_the_line_before() {
    let f = &UselessInheritDocComment;
    assert_fixes(
        f,
        "<?php\n/** @inheritdoc */\nclass A {}",
        "<?php\nclass A {}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    // a\n    /** @inheritdoc */\n    public int $a;\n}",
        "<?php class A {\n    // a\n    public int $a;\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    const A = 1; /** @inheritdoc */\n    public int $a;\n}",
        "<?php class A {\n    const A = 1; \n    public int $a;\n}",
    );
}

#[test]
fn type_of_a_constant() {
    let f = &UselessConstantTypeHint;
    assert_fixes(
        f,
        "<?php class A {\n    /** @var int */\n    const A = 1;\n}",
        "<?php class A {\n    const A = 1;\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    /**\n     * Text\n     * \n     * @var int\n     */\n    const A = 1;\n}",
        "<?php class A {\n    /**\n     * Text\n     * \n     */\n    const A = 1;\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    /**\n     * @var int\n     * @deprecated\n     */\n    const A = 1;\n}",
        "<?php class A {\n    const A = 1;\n}",
    );
    assert_fixes(
        f,
        "<?php class A {\n    /**\n     * Text\n     * @var int\n     * @see B\n     */\n    const A = 1;\n}",
        "<?php class A {\n    /**\n     * Text\n     * @see B\n     */\n    const A = 1;\n}",
    );
}

#[test]
fn order_of_throws() {
    let f = &ThrowsAnnotationsOrder;
    assert_fixes(
        f,
        "<?php\n/**\n * @throws C\n * @throws \\B why\n * @throws a|D\n */\nfunction a() {}",
        "<?php\n/**\n * @throws a|D\n * @throws \\B why\n * @throws C\n */\nfunction a() {}",
    );
    assert_fixes(
        f,
        "<?php\n/**\n * @throws B\n * @return int\n * @throws A\n */\nfunction a() {}",
        "<?php\n/**\n * @throws A\n * @return int\n * @throws B\n */\nfunction a() {}",
    );
}

#[test]
fn array_types() {
    let f = &DisallowArrayTypeHintSyntax::default();
    let fixes = |from: &str, to: &str, function: &str| {
        let code = |tag: &str| format!("<?php\n/**\n * {tag}\n */\n{function} {{}}");
        assert_fixes(f, &code(from), &code(to));
    };
    let plain = "function a($a)";
    fixes("@param A[] $a", "@param array<A> $a", plain);
    fixes("@param A[][] $a", "@param array<array<A>> $a", plain);
    fixes("@param (A|B)[] $a", "@param array<A|B> $a", plain);
    fixes("@param A[]|array $a", "@param array<A> $a", plain);
    fixes("@param A[]|B $a", "@param array<A>|B $a", plain);
    fixes("@param A<b,c>[] $a", "@param array<A<b, c>> $a", plain);
    fixes(
        "@param array{a: int[]} $a",
        "@param array{a: ?array<int>} $a",
        "function a(?array $a)",
    );
    fixes("@return A[]", "@return B<A>", "function a(): B");
    // the sniff takes the native type for any array type, whatever it is
    fixes("@return A[]", "@return B|null<A>", "function a(): B|null");
    fixes("@return C<A[]>", "@return C<C<A>>", "function a(): C");
    fixes(
        "@param A[] $a",
        "@param mixed<A> $a",
        "function a(mixed $a)",
    );
}

#[test]
fn imports_of_the_same_namespace() {
    let f = &UseFromSameNamespace;
    assert_fixes(
        f,
        "<?php namespace A;\nuse A\\B;\nuse A\\B\\C;\nuse A\\D as E;\n",
        "<?php namespace A;\nuse A\\B\\C;\nuse A\\D as E;\n",
    );
    assert_fixes(
        f,
        "<?php namespace A; use A\\B;use A\\C; foo();",
        "<?php namespace A; foo();",
    );
    assert_keeps(f, "<?php namespace A;\nuse A\\B, C\\D;\n");
    assert_fixes(
        f,
        "<?php\nuse B;\nuse \\C;\nuse D as E;\nuse F\\G;\n",
        "<?php\nuse D as E;\nuse F\\G;\n",
    );
}

#[test]
fn global_constants() {
    let f = &FullyQualifiedGlobalConstants::default();
    assert_fixes(
        f,
        "<?php namespace A; echo PHP_EOL, FOO, \\BAR, B\\C, true, D::E;",
        "<?php namespace A; echo \\PHP_EOL, \\FOO, \\BAR, B\\C, true, D::E;",
    );
    assert_keeps(f, "<?php echo PHP_EOL;");
    assert_keeps(f, "<?php namespace A; use function count, is_int;");
    assert_keeps(
        f,
        "<?php namespace A; class B { use C, D { e as private f; __call as g; } }",
    );
    assert_keeps(
        f,
        "<?php declare(strict_types=1); namespace A; echo __DIR__, (string) (int) $a, ( string ) $a; exit;",
    );
    assert_keeps(f, "<?php namespace A; use const B\\C; echo C;");
    assert_keeps(f, "<?php namespace A; use const B as C; echo C;");
    assert_keeps(f, "<?php namespace A; const B = 1; echo B;");
    // the names of property hooks are no constants, what they return is
    assert_fixes(
        f,
        "<?php namespace A; class B { public int $a { get => FOO; final set { $this->a = BAR; } } }",
        "<?php namespace A; class B { public int $a { get => \\FOO; final set { $this->a = \\BAR; } } }",
    );
    assert_keeps(
        f,
        "<?php namespace A; class B { public $a { #[C] &get => $this->a; set($v) => $v; } }",
    );
    assert_keeps(
        f,
        "<?php namespace A; interface B { public int $a { get; set; } }",
    );
}
